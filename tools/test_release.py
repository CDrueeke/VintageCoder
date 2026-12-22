#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Tests fuer tools/release.py (Parser, Abhaengigkeiten, Staging, Verbotsscan). Nur Standardbibliothek.

Aufruf (Arbeitsordner egal):
  python3 tools/test_release.py            alle Tests
  python3 tools/test_release.py -v         ausfuehrlich
  python3 tools/test_release.py -h         diese Hilfe

Beispiel:
  python3 tools/test_release.py ParserTests
"""
import hashlib, io, json, os, pathlib, re, shutil, subprocess, sys, tempfile, unittest
from contextlib import redirect_stdout

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import release  # noqa: E402

TESTDATA = os.path.join(HERE, "testdata")


def rows_for(ids, reg, stand=None):
    """Auswahlzeilen fuer alle Registry-Kennungen; nur ids sind angehakt."""
    st = stand or {}
    return [{"id": k, "label": k, "stand": st.get(k, "Stabil"), "checked": k in ids, "section": "", "line": i} for i, k in enumerate(reg["features"], 1)]


class BuildPfadeTests(unittest.TestCase):
    """Release-Build ohne Pfade der Build-Umgebung: `--remap-path-prefix` und Pfadscan."""

    def test_release_env_ergaenzt_rustflags_und_laesst_das_vorhandene(self):
        env = release.release_env({"RUSTFLAGS": "-C target-cpu=native", "HOME": "/x"})
        self.assertTrue(env["RUSTFLAGS"].startswith("-C target-cpu=native --remap-path-prefix="))
        self.assertIn("--remap-path-prefix=%s=/build" % release.ROOT, env["RUSTFLAGS"])
        self.assertIn("=/cargo", env["RUSTFLAGS"]); self.assertIn("=/home", env["RUSTFLAGS"])
        enc = release.release_env({"CARGO_ENCODED_RUSTFLAGS": "-Cfoo"})
        self.assertTrue(enc["CARGO_ENCODED_RUSTFLAGS"].startswith("-Cfoo\x1f--remap-path-prefix=")); self.assertNotIn("RUSTFLAGS", enc)

    def test_reihenfolge_projektordner_zuletzt(self):
        # rustc nimmt bei mehreren Treffern den letzten: Quellordner und Cargo vor dem allgemeinen Benutzerordner waere falsch
        ziele = [b for _, b in release.remap_pairs()]
        self.assertEqual(ziele[0], "/home"); self.assertEqual(ziele[-1], "/build")

    def test_pfadscan_projektordner_nur_als_ganzer_pfadanfang(self):
        # Docker-Build: Quelle unter /src; "/src" steckt aber in jedem Cargo-Pfad (.../registry/src/...): kein Fund
        with tempfile.TemporaryDirectory() as t:
            f = os.path.join(t, "prog")
            open(f, "wb").write(b"\x00panic at /cargo/registry/src/index.crates.io-abc/foo-1.0/src/lib.rs\x00crates/vc-x/src/main.rs\x00/build/x.rs\x00")
            self.assertEqual(release.path_leaks([f], home="/root", user="root", root="/src"), [])
            # ein tieferer Projektordner zaehlt, aber nur als ganzer Pfadanfang
            open(f, "wb").write(b"\x00panic at /srv/projekte/vc/crates/x/src/main.rs\x00")
            self.assertEqual(len(release.path_leaks([f], home="/root", user="root", root="/srv/projekte/vc")), 1)
            open(f, "wb").write(b"\x00panic at /var/srv/projekte/vc2/x.rs und /xsrv/projekte/vc/x.rs\x00")
            self.assertEqual(release.path_leaks([f], home="/root", user="root", root="/srv/projekte/vc"), [])
            # echter Benutzerpfad schlaegt an
            U = "/Us" + "ers"  # nicht ausgeschrieben (Verbotsscan des Exports)
            open(f, "wb").write(b"\x00" + U.encode() + b"/Beispielname/Projekte/vc/src/lib.rs\x00")
            self.assertEqual(len(release.path_leaks([f], home=U + "/Beispielname", user="Beispielname", root="/src")), 1)

    def test_pfadscan_findet_pfade_nennt_nur_zahl_und_dateien(self):
        with tempfile.TemporaryDirectory() as t:
            sauber, schmutzig = os.path.join(t, "sauber"), os.path.join(t, "schmutzig")
            U, W = "/Us" + "ers", "C:\\Us" + "ers"  # nicht ausgeschrieben, damit der Verbotsscan den Test nicht als Fund wertet
            # frei stehender Text mit /Users/ (Beispiele, Schwaerzungslisten) ist kein Fund
            open(sauber, "wb").write((b"\x00panic at /cargo/registry/src/x/lib.rs\x00 Beispiel " + U.encode() + b"/ich/Projekte/demo \x00 ~" + U.encode() + b"//home/\\" + U[1:].encode() + b"\\users"))
            open(schmutzig, "wb").write((b"\x00panic at " + U.encode() + b"/Beispielname/.cargo/registry/src/x/lib.rs\x00" + W.encode() + b"\\Anderer\\.rustup\\toolchains\x00"))
            r = release.path_leaks([sauber, schmutzig], home=U + "/Beispielname", user="Beispielname")
            self.assertEqual([os.path.basename(f) for f, _ in r], ["schmutzig"]); self.assertGreaterEqual(r[0][1], 2)
            self.assertEqual(release.path_leaks([sauber], home=U + "/Beispielname", user="Beispielname"), [])
            buf = io.StringIO()
            with redirect_stdout(buf):
                rc = release.main(["pfadscan", schmutzig, "--home", U + "/Beispielname", "--user", "Beispielname"])
            self.assertEqual(rc, 1); self.assertNotIn("Beispielname", buf.getvalue().replace(os.path.basename(schmutzig), "")); self.assertIn("schmutzig", buf.getvalue())


class BuildPaketeTests(unittest.TestCase):
    def test_stage_build_baut_die_oberflaeche_nur_mit_ide_app(self):
        self.assertEqual(release.build_pakete(True, "egui"), ["-p", "vc-cli", "-p", "vc-lsp", "-p", "vc-gui", "--features", "vc-gui/portal-dialoge"])
        self.assertEqual(release.build_pakete(True), ["-p", "vc-cli", "-p", "vc-lsp"])   # Standard: tauri (vc-shell folgt in bau_tauri)
        self.assertEqual(release.build_pakete(False), ["-p", "vc-cli", "-p", "vc-lsp"])

    def test_tauri_oberflaeche_wird_nicht_ueber_vc_gui_gebaut(self):
        """Beide Oberflaechen heissen `vintagecoder`: bei tauri baut der erste Aufruf nur vc-cli und vc-lsp, vc-shell folgt in `bau_tauri`."""
        self.assertEqual(release.build_pakete(True, "tauri"), ["-p", "vc-cli", "-p", "vc-lsp"])
        self.assertEqual(release.build_pakete(True, "egui"), ["-p", "vc-cli", "-p", "vc-lsp", "-p", "vc-gui", "--features", "vc-gui/portal-dialoge"])

    def test_tauri_binaer_braucht_eingebettetes_frontend(self):
        with tempfile.TemporaryDirectory() as t:
            ohne, mit = os.path.join(t, "ohne"), os.path.join(t, "mit")
            with open(ohne, "wb") as f:
                f.write(b"\x7fELF http://localhost:1420 ")
            with open(mit, "wb") as f:
                f.write(b"\x7fELF /assets/index-AbC123.js ")
            self.assertIn("kein eingebettetes Frontend", release.pruefe_tauri_binaer(ohne))
            self.assertIsNone(release.pruefe_tauri_binaer(mit))
            self.assertIn("nicht lesbar", release.pruefe_tauri_binaer(os.path.join(t, "fehlt")))

    def test_oberflaeche_ist_ein_workspace_paket_mit_programm_vintagecoder(self):
        """`vintagecoder` kommt aus crates/vc-gui (kein vc-app mehr); sonst baut `stage --build` die IDE nie."""
        root = pathlib.Path(__file__).resolve().parent.parent
        self.assertIn('name = "vintagecoder"', (root / "crates" / "vc-gui" / "Cargo.toml").read_text(encoding="utf-8"))
        self.assertFalse((root / "crates" / "vc-app").exists())


class RepoDateienTests(unittest.TestCase):
    def test_skript_ohne_ausfuehrungsrecht_und_crlf_werden_gemeldet(self):
        rows = [("100755", "i/lf", "tools/a.sh"), ("100644", "i/lf", "tools/b.sh"), ("100644", "i/lf", "docs/c.sh"),
                ("100644", "i/crlf", "tools/d.py"), ("100644", "i/crlf", "examples/e.bas"), ("100755", "i/crlf", "installer/f.sh")]
        m = release.repo_file_issues(rows)
        self.assertEqual(len(m), 3, m)
        self.assertTrue(any("tools/b.sh" in x and "Ausführungsrecht" in x for x in m))
        self.assertTrue(any("tools/d.py" in x and "CRLF" in x for x in m))
        self.assertTrue(any("installer/f.sh" in x and "CRLF" in x for x in m))

    def test_repository_ist_in_ordnung(self):
        self.assertEqual(release.check_repo_files_fehler(), [])


class BeispielRomTests(unittest.TestCase):
    def test_roms_und_pakete_in_beispielen_werden_gemeldet(self):
        with tempfile.TemporaryDirectory() as t:
            for rel in ("examples/c64/a/main.asm", "examples/c64/a/roms/c64/kernal.bin", "examples/c64/a/roms/README.md",
                        "examples/c64/a/chargen.ROM", "examples/c64/a/a.vcpack"):
                p = os.path.join(t, rel)
                os.makedirs(os.path.dirname(p), exist_ok=True)
                with open(p, "wb") as f:
                    f.write(b"x")
            m = release.example_rom_issues(t)
            self.assertEqual(len(m), 3, m)
            self.assertFalse(any("main.asm" in x or "README" in x for x in m), m)

    def test_repository_beispiele_ohne_roms(self):
        self.assertEqual(release.example_rom_issues(), [])


class ParserTests(unittest.TestCase):
    def test_haekchen_schreibweisen(self):
        text = "\n".join(["| Kennung | A | Stand | Release |", "|---|---|---|---|"] +
                          ["| `STU-T%d` | x | Beta | %s |" % (i, m) for i, m in enumerate(["[x]", "[X]", "[ X]", "[X ]", "[ x]", "[x ]", "[ ]", "[]", ""])])
        rows, problems = release.parse_features(text)
        self.assertEqual([r["checked"] for r in rows], [True] * 6 + [False] * 3)
        self.assertEqual(problems, [])

    def test_unlesbares_haekchen(self):
        rows, problems = release.parse_features("| `STU-A` | x | Beta | ja |\n")
        self.assertEqual(rows, [])
        self.assertEqual(len(problems), 1)

    def test_kommentare_und_fremde_tabellen_werden_ignoriert(self):
        text = "<!--\n| `STU-MUSTER` | x | Beta | [x] |\n-->\n| Name | Wert |\n|---|---|\n| `foo` | [x] |\n| STU-OHNE | x | Beta | [x] |\n| `STU-ECHT` | Text | Beta | [x] |\n"
        rows, _ = release.parse_features(text)
        self.assertEqual([r["id"] for r in rows], ["STU-ECHT"])

    def test_abschnitt_und_stand(self):
        rows, _ = release.parse_features("## 2. Studios\n\n| Kennung | S | Stand | Release |\n|---|---|---|---|\n| `STU-X` | a | Beta | [x] |\n")
        self.assertEqual((rows[0]["section"], rows[0]["stand"], rows[0]["label"]), ("2. Studios", "Beta", "a"))

    def test_status_parser(self):
        st = release.parse_status("| Kennung | Bestandteil | Stand | Hinweise |\n|---|---|---|---|\n| `BAS-B2A` | x | In Arbeit | h |\n\n| Kennung | Hinweise |\n|---|---|\n| `SYS-C64` | text |\n")
        self.assertEqual(st, {"BAS-B2A": "In Arbeit"})

    def test_echte_features_datei(self):
        with open(os.path.join(release.ROOT, "FEATURES.md"), encoding="utf-8") as f:
            rows, problems = release.parse_features(f.read())
        self.assertEqual(problems, [])
        self.assertEqual(len(rows), 33)
        self.assertEqual(len({r["id"] for r in rows}), 33)


class GlobTests(unittest.TestCase):
    def test_brace_und_stern(self):
        g = release.Globs(["data/chips/{vic2,sid}.chip.json", "data/sys/c64/**", "*/jumprun"])
        self.assertTrue(g.match("data/chips/sid.chip.json"))
        self.assertFalse(g.match("data/chips/ted.chip.json"))
        self.assertTrue(g.match("data/sys/c64/b2a/rt_zp.asm"))
        self.assertTrue(g.match("c64/jumprun"))
        self.assertFalse(g.match("c64/x/jumprun"))
        self.assertEqual(g.unmatched(), [])

    def test_unmatched(self):
        g = release.Globs(["a/*.x", "b/**"])
        g.match("a/1.x")
        self.assertEqual(g.unmatched(), ["b/**"])


class RegistryTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.reg = release.load_registry()

    def test_check_auf_dem_repository_ist_gruen(self):
        res = release.Result()
        with open(os.path.join(release.ROOT, "FEATURES.md"), encoding="utf-8") as f:
            rows, problems = release.parse_features(f.read())
        release.check_ids(rows, self.reg, res)
        release.check_filesystem(self.reg, res)
        self.assertEqual(res.errors + problems, [])

    def test_kennung_fehlt_in_registry_und_umgekehrt(self):
        rows = rows_for(set(), self.reg)
        res = release.Result()
        release.check_ids(rows[:-1] + [{"id": "STU-NEU", "label": "", "stand": "Beta", "checked": False, "section": "", "line": 99}], self.reg, res)
        self.assertTrue(any("STU-NEU fehlt in release/registry.json" in e for e in res.errors))
        self.assertTrue(any("steht nicht in FEATURES.md" in e for e in res.errors))

    def test_doppelte_kennung(self):
        rows = rows_for(set(), self.reg)
        res = release.Result()
        release.check_ids(rows + [dict(rows[0], line=99)], self.reg, res)
        self.assertTrue(any("doppelt" in e for e in res.errors))

    def test_jedes_beispiel_hat_genau_ein_paket(self):
        for proj in release.example_projects(self.reg):
            pkg, hits = release.project_package(self.reg, proj)
            self.assertEqual(len(hits), 1, proj)

    def test_vcs2600_nie(self):
        eff = set(self.reg["features"])
        shipped, _ = release.data_files_to_ship(eff, self.reg)
        self.assertFalse([p for p in shipped if "vcs2600" in p])


class DependencyTests(unittest.TestCase):
    """Jede Zeile der Abhaengigkeitstabelle (Konzept 4.2) einzeln: Verletzung = Fehler, Erfuellung = gruen."""

    @classmethod
    def setUpClass(cls):
        cls.reg = release.load_registry()
        cls.feats = cls.reg["features"]

    def run_sel(self, ids, **kw):
        eff, skipped, res = release.resolve(rows_for(set(ids), self.reg), self.reg, **kw)
        return eff, skipped, res

    def test_harte_abhaengigkeiten_je_zeile(self):
        for fid, f in self.feats.items():
            for need in f.get("needs", []):
                if need == "IDE-APP":
                    continue                       # Studios ohne IDE werden uebersprungen, kein Fehler (eigener Test)
                with self.subTest(fid=fid, need=need):
                    _, _, res = self.run_sel([fid])
                    self.assertTrue(any(fid in e and need in e for e in res.errors), res.errors)
                    others = [n for n in f["needs"] if n != need]
                    _, _, ok = self.run_sel([fid] + f["needs"])
                    self.assertFalse([e for e in ok.errors if "braucht" in e], ok.errors)

    def test_mindestens_eines_je_zeile(self):
        for fid, f in self.feats.items():
            anyn = f.get("needs_any")
            if not anyn:
                continue
            with self.subTest(fid=fid):
                base = ["IDE-APP"] if "IDE-APP" in f.get("needs", []) else []
                _, _, bad = self.run_sel([fid] + f.get("needs", []) + base)
                self.assertTrue(any("mindestens eines" in e for e in bad.errors), bad.errors)
                for a in anyn:
                    _, _, good = self.run_sel([fid, a] + f.get("needs", []) + base)
                    self.assertFalse([e for e in good.errors if "mindestens eines" in e], (a, good.errors))

    def test_studio_ohne_ide_wird_uebersprungen(self):
        eff, skipped, res = self.run_sel(["STU-SPRITE", "SYS-C64"])
        self.assertIn("STU-SPRITE", skipped)
        self.assertNotIn("STU-SPRITE", eff)
        self.assertEqual(res.errors, [])
        self.assertTrue(any("uebersprungen" in n for n in res.notes))

    def test_hinweis_nennt_was_anzukreuzen_ist(self):
        _, _, res = self.run_sel(["HW-MEGA65"], allow_unfinished=True)
        self.assertTrue(any("HW-MEGA65 braucht SYS-MEGA65: bitte SYS-MEGA65" in e for e in res.errors), res.errors)

    def test_auto_deps(self):
        eff, _, res = self.run_sel(["EMU-XEMU"], auto_deps=True)
        self.assertIn("SYS-MEGA65", eff)
        self.assertTrue(any("--auto-deps" in n for n in res.notes))
        self.assertEqual(res.errors, [])

    def test_stand_unter_beta(self):
        reg = dict(self.reg, preview_ok=[])
        rows = rows_for({"SYS-PET"}, reg, {"SYS-PET": "Spike"})
        _, _, res = release.resolve(rows, reg)
        self.assertTrue(any("SYS-PET" in e and "Spike" in e for e in res.errors))
        _, _, res = release.resolve(rows, reg, allow_unfinished=True)
        self.assertEqual(res.errors, [])
        self.assertTrue(any("allow-unfinished" in w for w in res.warnings))

    def test_vorschau_freigegeben(self):
        # preview_ok: bewusst freigegebene Zeilen unter Beta werden als Vorschau ausgeliefert, ohne --allow-unfinished
        reg = dict(self.reg, preview_ok=["SYS-PET"])
        rows = rows_for({"SYS-PET"}, reg, {"SYS-PET": "Spike"})
        _, _, res = release.resolve(rows, reg)
        self.assertEqual(res.errors, [])
        self.assertTrue(any("Vorschau" in w for w in res.warnings))

    def test_beispiel_nur_mit_target(self):
        eff, _, _ = self.run_sel(["EX-HELLO", "SYS-C64"])
        ex = release.examples_to_ship(eff, self.reg)
        self.assertTrue(ex)
        self.assertTrue(all(p.startswith("c64/") for p, _ in ex), ex)
        eff, _, _ = self.run_sel(["EX-HELLO"])
        self.assertEqual(release.examples_to_ship(eff, self.reg), [])

    def test_system_ohne_anbindung_warnt(self):
        _, _, res = self.run_sel(["SYS-C64"])
        self.assertTrue(any("keine Anbindung" in w for w in res.warnings))
        _, _, res = self.run_sel(["SYS-C64", "EMU-VICE"])
        self.assertFalse(any("keine Anbindung" in w for w in res.warnings))


class StageTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.tmp = tempfile.mkdtemp(prefix="test-release-")
        cls.reg = release.load_registry()

    @classmethod
    def tearDownClass(cls):
        shutil.rmtree(cls.tmp, ignore_errors=True)

    def stage(self, name, os_name="macos", extra=(), out=None):
        out = out or os.path.join(self.tmp, "%s-%s" % (name, os_name))
        buf = io.StringIO()
        with redirect_stdout(buf):
            rc = release.main(["stage", "--os", os_name, "--out", out, "--no-bin", "--force", "--features", os.path.join(TESTDATA, name + ".md")] + list(extra))
        return rc, out, buf.getvalue()

    def files(self, out):
        return {os.path.relpath(os.path.join(d, f), out).replace(os.sep, "/") for d, _, fs in os.walk(out) for f in fs}

    def test_staging_030_ohne_troxx_mit_prallball(self):
        """Zuschnitt 0.3.0: Troxx (alle Fassungen, auch der englische Spiegel) kommt erst 0.3.1; Prallball und die uebrigen Beispiele bleiben."""
        out = os.path.join(self.tmp, "echt-030")
        buf = io.StringIO()
        with redirect_stdout(buf):
            rc = release.main(["stage", "--os", "macos", "--out", out, "--no-bin", "--force", "--features", os.path.join(release.ROOT, "FEATURES.md")])
        self.assertEqual(rc, 0, buf.getvalue())
        fs = self.files(out)
        self.assertFalse([f for f in fs if "troxx" in f.lower()], "Troxx darf nicht im Paket sein")
        for rest in ("examples/c64/prallball/", "examples/en/c64/prallball/", "examples/c64/jumprun/"):
            self.assertTrue([f for f in fs if f.startswith(rest)], rest)

    def test_nur_kommandozeile_nur_c64(self):
        rc, out, log = self.stage("nur-cli-c64")
        self.assertEqual(rc, 0, log)
        files = self.files(out)
        self.assertFalse([f for f in files if "vintagecoder" in f.lower().replace("data/", "") and f.startswith(("bin/", "vintagecoder"))])
        self.assertEqual(sorted(f for f in files if f.startswith("data/targets/")), ["data/targets/c64.target.json"])
        self.assertEqual({f.split("/")[1] for f in files if f.startswith("examples/")}, {"c64", "en"})
        self.assertEqual({f.split("/")[2] for f in files if f.startswith("examples/en/")}, {"c64"}, "der englische Spiegel enthält nur ausgelieferte Systeme")
        self.assertFalse([f for f in files if f.startswith(("macos/Info", "data/sys/atari8bit", "data/sys/mega65", "data/sys/vcs2600"))])
        rj = json.load(open(os.path.join(out, "data", "release.json"), encoding="utf-8"))
        self.assertEqual((rj["ide"], rj["studios"], rj["links"], rj["targets"], rj["examples"]), (False, [], [], ["c64"], ["EX-HELLO"]))
        self.assertIn("data/cli/build.json", files)
        self.assertIn("release-report.md", files)

    def test_englischer_beispielspiegel_folgt_den_ausgelieferten_projekten(self):
        rc, out, log = self.stage("nur-cli-c64")
        self.assertEqual(rc, 0, log)
        files = self.files(out)
        projekte = {"/".join(f.split("/")[1:3]) for f in files if f.startswith("examples/") and not f.startswith("examples/en/") and f.count("/") >= 3}
        spiegel = {"/".join(f.split("/")[2:4]) for f in files if f.startswith("examples/en/")}
        self.assertTrue(spiegel, "kein englischer Spiegel im Staging")
        self.assertLessEqual(spiegel, projekte, "Spiegel ohne ausgeliefertes Projekt")
        self.assertIn("examples/en/c64/hello/hello.asm", files)

    def test_beispielbilder_kommen_als_projektbild_ins_paket(self):
        """release/beispielbilder/<system>-<name>.png wird zu examples/<system>/<name>/projektbild.png im Staging (nie im Quelltext unter examples/)."""
        rc, out, text = self.stage("voll", "macos")
        self.assertEqual(rc, 0, text)
        files = self.files(out)
        bilder = {f for f in files if f.endswith("/projektbild.png") and f.startswith("examples/")}
        self.assertIn("examples/c64/jumprun/projektbild.png", bilder)
        for b in bilder:   # jedes Bild hat seine Quelle im Repository
            sys_, name = b.split("/")[1:3]
            self.assertTrue(os.path.isfile(os.path.join(release.ROOT, "release", "beispielbilder", "%s-%s.png" % (sys_, name))), b)
        self.assertFalse([f for f in os.listdir(os.path.join(release.ROOT, "examples", "c64", "jumprun")) if f == "projektbild.png"], "im Quelltext liegen keine Beispielbilder")

    def test_standard_oberflaeche_ist_tauri(self):
        """Ohne --oberflaeche gilt tauri: ein Programm ohne eingebettetes Frontend wird abgelehnt, egui nur mit --oberflaeche egui."""
        bindir = os.path.join(self.tmp, "bin-std"); os.makedirs(bindir, exist_ok=True)
        for n in ("vcc", "vc-lsp", "vintagecoder"):
            with open(os.path.join(bindir, n), "w") as f:
                f.write("x")
        out = os.path.join(self.tmp, "std-out"); buf = io.StringIO()
        with redirect_stdout(buf):
            rc = release.main(["stage", "--os", "macos", "--out", out, "--bin-dir", bindir, "--force", "--features", os.path.join(TESTDATA, "nur-ide-c64-ohne-emulator.md")])
        self.assertEqual(rc, 1); self.assertIn("eingebettetes Frontend", buf.getvalue())

    def test_programme_vcc_und_lsp_immer_ide_nur_mit_ide(self):
        bindir = os.path.join(self.tmp, "fakebin")
        os.makedirs(bindir, exist_ok=True)
        for n in ("vcc", "vc-lsp", "vintagecoder"):
            with open(os.path.join(bindir, n), "w") as f:
                f.write("x")
        for name, ide in (("nur-cli-c64", False), ("nur-ide-c64-ohne-emulator", True)):
            out = os.path.join(self.tmp, "bin-" + name)
            buf = io.StringIO()
            with redirect_stdout(buf):
                rc = release.main(["stage", "--os", "macos", "--out", out, "--bin-dir", bindir, "--force", "--oberflaeche", "egui", "--features", os.path.join(TESTDATA, name + ".md")])
            self.assertEqual(rc, 0, buf.getvalue())
            self.assertEqual(sorted(os.listdir(os.path.join(out, "bin"))), ["vc-lsp", "vcc"] + (["vintagecoder"] if ide else []))

    def test_fehlendes_programm_ist_fehler(self):
        out = os.path.join(self.tmp, "kein-bin")
        buf = io.StringIO()
        with redirect_stdout(buf):
            rc = release.main(["stage", "--os", "linux", "--out", out, "--bin-dir", os.path.join(self.tmp, "gibtsnicht"), "--features", os.path.join(TESTDATA, "nur-cli-c64.md")])
        self.assertEqual(rc, 1)
        self.assertIn("nicht gefunden", buf.getvalue())

    def test_atari_ohne_andere_systeme(self):
        rc, out, log = self.stage("nur-cli-atari")
        self.assertEqual(rc, 0, log)
        files = self.files(out)
        self.assertEqual(sorted(os.path.basename(f) for f in files if f.startswith("data/targets/")), ["atari8.target.json"])
        self.assertTrue(any(f.startswith("data/sys/atari8bit/") for f in files))
        self.assertFalse([f for f in files if f.startswith(("data/sys/c64", "data/sys/mega65", "data/sys/plus4"))])
        self.assertIn("examples/atari/jumprun/lib/core.asm", files)
        self.assertTrue(all(f.split("/")[1] == "atari" for f in files if f.startswith("examples/") and not f.startswith("examples/en/")))
        self.assertTrue(all(f.split("/")[2] == "atari" for f in files if f.startswith("examples/en/")), "englischer Spiegel nur für ausgelieferte Systeme")
        self.assertIn("data/args/atari800.json", files)
        self.assertNotIn("data/args/altirra.json", files)

    def test_lizenzdateien_liegen_in_jedem_staging(self):
        """LICENSING.md und LICENSES/MIT-0.txt gehören zu Windows-Setup, macOS-App und Linux-Paketen (Lizenzfreigabe 0.2.1)."""
        for os_name, prefix in (("windows", ""), ("macos", ""), ("linux", "usr/share/doc/vintagecoder/")):
            rc, out, log = self.stage("nur-cli-c64", os_name)
            self.assertEqual(rc, 0, log)
            files = self.files(out)
            for f in ("LICENSE", "LICENSING.md", "LICENSES/MIT-0.txt"):
                self.assertIn(prefix + f, files, "%s fehlt im Staging für %s" % (f, os_name))

    def test_installer_und_app_paket_nehmen_die_lizenzdateien_mit(self):
        iss = open(os.path.join(release.ROOT, "installer", "vintagecoder.iss"), encoding="utf-8-sig").read()
        self.assertIn("LICENSING.md", iss)
        self.assertIn("LICENSES\\*", iss)
        self.assertIn("InfoBeforeFile: \"lizenzhinweis.txt\"", iss)
        self.assertIn("InfoBeforeFile: \"lizenzhinweis-en.txt\"", iss)
        mac = open(os.path.join(release.ROOT, "installer", "build-macos.sh"), encoding="utf-8").read()
        self.assertEqual(mac.count("LICENSING.md"), 3, "App (Resources), Abbild und Kommandozeilen-Archiv")
        self.assertIn('"$APP/Contents/Resources/LICENSES"', mac)

    def test_lizenzhinweis_des_installers_gleicht_dem_programmtext(self):
        src = open(os.path.join(release.ROOT, "crates", "vc-i18n", "catalog", "de", "license.ftl"), encoding="utf-8").read()
        m = re.search(r'^license-notice-short = (.*)$', src, re.M)
        txt = open(os.path.join(release.ROOT, "installer", "lizenzhinweis.txt"), encoding="utf-8-sig").read().strip()
        self.assertEqual(txt, m.group(1))
        src_en = open(os.path.join(release.ROOT, "crates", "vc-i18n", "catalog", "en", "license.ftl"), encoding="utf-8").read()
        m_en = re.search(r'^license-notice-short = (.*)$', src_en, re.M)
        txt_en = open(os.path.join(release.ROOT, "installer", "lizenzhinweis-en.txt"), encoding="utf-8-sig").read().strip()
        self.assertEqual(txt_en, m_en.group(1))

    def test_voll_und_betriebssysteme(self):
        for os_name, marker in (("windows", "installer.inc"), ("macos", "macos/Kommandozeile installieren.command"), ("linux", "usr/share/man/man1/vcc.1")):
            rc, out, log = self.stage("voll", os_name)
            self.assertEqual(rc, 0, log)
            self.assertIn(marker, self.files(out), os_name)
        inc = open(os.path.join(self.tmp, "voll-windows", "installer.inc"), encoding="utf-8").read()
        self.assertIn("#define HasIde", inc)
        self.assertIn("#define HasExamples", inc)
        rc, out, _ = self.stage("nur-cli-c64", "windows")
        inc = open(os.path.join(out, "installer.inc"), encoding="utf-8").read()
        self.assertNotIn("HasIde", inc)
        self.assertIn("HasExamples", inc)

    def test_reproduzierbar(self):
        def digest(out):
            h = hashlib.sha256()
            for f in sorted(self.files(out)):
                h.update(f.encode()); h.update(open(os.path.join(out, f), "rb").read())
            return h.hexdigest()
        _, a, _ = self.stage("nur-cli-atari", extra=["--reproducible"], out=os.path.join(self.tmp, "r1"))
        _, b, _ = self.stage("nur-cli-atari", extra=["--reproducible"], out=os.path.join(self.tmp, "r2"))
        self.assertEqual(digest(a), digest(b))

    def test_linux_archiv(self):
        rc, out, log = self.stage("nur-cli-c64", "linux", extra=["--archive", "--reproducible"], out=os.path.join(self.tmp, "lin"))
        self.assertEqual(rc, 0, log)
        self.assertTrue(os.path.exists(out + ".tar.gz"))
        import tarfile
        with tarfile.open(out + ".tar.gz") as tf:
            names = tf.getnames()
        self.assertTrue(any(n.endswith("/data/release.json") for n in names))
        self.assertFalse(any(n.endswith("vintagecoder.desktop") for n in names))

    def test_nicht_leeres_ziel_ohne_force(self):
        out = os.path.join(self.tmp, "voll-vorhanden")
        os.makedirs(out)
        open(os.path.join(out, "x"), "w").close()
        buf = io.StringIO()
        with redirect_stdout(buf):
            rc = release.main(["stage", "--os", "macos", "--out", out, "--no-bin", "--features", os.path.join(TESTDATA, "nur-cli-c64.md")])
        self.assertEqual(rc, 1)

    def test_abhaengigkeit_bricht_stage_ab(self):
        bad = os.path.join(self.tmp, "bad.md")
        with open(bad, "w", encoding="utf-8") as f, open(os.path.join(TESTDATA, "nur-cli-c64.md"), encoding="utf-8") as src:
            f.write(src.read().replace("| `EMU-XEMU` | Xemu (MEGA65) | Beta | [ ]", "| `EMU-XEMU` | Xemu (MEGA65) | Beta | [x]"))
        out = os.path.join(self.tmp, "bad-out")
        buf = io.StringIO()
        with redirect_stdout(buf):
            rc = release.main(["stage", "--os", "macos", "--out", out, "--no-bin", "--features", bad])
        self.assertEqual(rc, 1)
        self.assertIn("EMU-XEMU braucht SYS-MEGA65", buf.getvalue())
        self.assertFalse(os.path.exists(out))


class ForbiddenScanTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.mkdtemp(prefix="test-release-scan-")
        self.reg = release.load_registry()

    def tearDown(self):
        shutil.rmtree(self.tmp, ignore_errors=True)

    def put(self, rel, data):
        p = os.path.join(self.tmp, rel)
        os.makedirs(os.path.dirname(p), exist_ok=True)
        with open(p, "wb") as f:
            f.write(data)

    def test_emulator_programmdatei(self):
        self.put("bin/x64sc", b"x")
        self.put("Altirra64.exe", b"x")
        errs, _ = release.forbidden_scan(self.tmp, self.reg)
        self.assertEqual(len(errs), 2, errs)

    def test_rom_treffer_ueber_pruefsumme(self):
        roms = release.load_json(os.path.join(release.ROOT, "data", "roms", "known.json"))["roms"]
        # eine Datei gleicher Groesse, aber anderer Inhalt: kein Treffer
        r = roms[0]
        self.put("data/x.bin", b"\x00" * int(r["size"]))
        errs, _ = release.forbidden_scan(self.tmp, self.reg)
        self.assertEqual(errs, [])

    def test_namen_anderer_ides(self):
        w = release.ide_words(self.reg)
        self.put("data/help/a.md", ("Oeffne das Projekt in %s.\n" % w[1]).encode())
        self.put("examples/c64/x/readme.md", (w[0] + "\n").encode())
        self.put("README.md", ("%s Erweiterung\n" % w[9]).encode())
        errs, warns = release.forbidden_scan(self.tmp, self.reg)
        self.assertEqual(len(errs), 2, errs)          # data/ und examples/ sind Fehler
        self.assertEqual(len(warns), 1, warns)        # feste Dateien nur Warnung

    def test_technischer_name_nur_in_der_editor_erweiterung(self):
        tech = release.technical_ide_token()
        w = release.ide_words(self.reg)
        # erlaubt: Kleinschreibung im Quelltext der Erweiterung (Staging-Pfad je System verschieden)
        self.put("editors/ext/extension.js", ('require("%s")\n' % tech).encode())
        self.put("usr/share/doc/vintagecoder/editors/ext/package.json", ('{"engines": {"%s": "^1"}}\n' % tech).encode())
        errs, warns = release.forbidden_scan(self.tmp, self.reg)
        self.assertEqual((errs, warns), ([], []))
        # verboten: überall sonst, und die Schreibweisen der Wortliste auch in der Erweiterung
        self.put("docs/a.md", ("%s\n" % tech).encode())
        self.put("editors/ext/README.md", ("%s\n" % w[9]).encode())
        errs, warns = release.forbidden_scan(self.tmp, self.reg)
        self.assertEqual(len(warns), 2, warns)

    def test_wortliste_steht_nicht_im_klartext(self):
        raw = open(os.path.join(release.ROOT, "release", "registry.json"), encoding="utf-8").read()
        for w in release.ide_words(self.reg):
            self.assertNotIn(w, raw)

    def test_staging_von_data_und_examples_ist_frei_von_ide_namen(self):
        eff = set(self.reg["features"])
        data, _ = release.data_files_to_ship(eff, self.reg)
        for p in data:
            if os.path.splitext(p)[1] in release.TEXT_EXT:
                text = open(os.path.join(release.ROOT, p), encoding="utf-8", errors="replace").read()
                for w in release.ide_words(self.reg):
                    self.assertNotIn(w, text, p)


class CliTests(unittest.TestCase):
    def test_hilfe_aller_unterbefehle(self):
        for args in ([], ["check"], ["plan"], ["stage"], ["bootstrap"]):
            r = subprocess.run([sys.executable, os.path.join(HERE, "release.py")] + args + ["-h"], capture_output=True, text=True)
            self.assertEqual(r.returncode, 0, args)
            self.assertIn("usage", r.stdout)
        top = subprocess.run([sys.executable, os.path.join(HERE, "release.py"), "-h"], capture_output=True, text=True).stdout
        self.assertIn("Beispiele:", top)

    def test_check_und_plan_laufen(self):
        for cmd in ("check", "plan"):
            r = subprocess.run([sys.executable, os.path.join(HERE, "release.py"), cmd], capture_output=True, text=True)
            self.assertEqual(r.returncode, 0, r.stdout + r.stderr)

    def test_explain(self):
        r = subprocess.run([sys.executable, os.path.join(HERE, "release.py"), "check", "--explain", "SYS-MEGA65"], capture_output=True, text=True)
        self.assertEqual(r.returncode, 0)
        self.assertIn("EMU-XEMU", r.stdout)


class FeedTests(unittest.TestCase):
    LOG = "# x\n\n## Unveröffentlicht\n\n- [Neu] später\n\n## 0.2.0 (Funktionspaket)\n\nNeu in 0.2.0\n\n### Bereich\n\n- a\n\n## 0.1.1\n\nFehler\n\n## 0.1.0 (Alpha)\n\nErste.\n"

    def feed(self, version="0.2.0", yanked=(), seq=3, **kw):
        return release.build_feed(self.LOG, version, list(yanked), seq, "2026-12-02T09:00:00Z", **kw)

    def test_aufbau(self):
        d = self.feed(project_format=2)
        self.assertEqual((d["format"], d["sequence"], d["channel"], d["latest"], d["project_format"]), (1, 3, "stable", "0.2.0", 2))
        self.assertEqual([r["version"] for r in d["releases"]], ["0.2.0", "0.1.1", "0.1.0"])
        self.assertEqual(d["releases"][0]["title"], "0.2.0 (Funktionspaket)")
        self.assertTrue(d["releases"][0]["notes"].startswith("Neu in 0.2.0"))
        self.assertNotIn("später", json.dumps(d))          # 'Unveröffentlicht' gehört nicht in die Liste
        self.assertEqual(release.validate_feed(d), [])

    def test_zurueckgezogen_und_latest(self):
        d = self.feed(version="0.1.1", yanked=["0.2.0"])
        self.assertEqual((d["latest"], d["yanked"]), ("0.1.1", ["0.2.0"]))
        with self.assertRaises(release.ReleaseError):
            self.feed(version="0.1.0", yanked=[])              # 0.2.0 ist neuer: --version passt nicht zur höchsten Version
        with self.assertRaises(release.ReleaseError):
            self.feed(version="0.3.0")                          # Abschnitt fehlt

    def test_strenge_versionsnummern(self):
        for bad in ("1.2", "01.2.3", "1.2.3.4", "1.2.3-beta", "v1.2.3", "1.2.x", "", "12345.0.0"):
            with self.assertRaises(release.ReleaseError, msg=bad):
                release.version_key(bad)
        self.assertEqual(release.version_key("0.10.2"), (0, 10, 2))

    def test_keine_adressen_im_manifest(self):
        d = self.feed(); d["releases"][0]["url"] = "https://example.invalid"
        self.assertTrue(release.validate_feed(d))

    def test_befehl_schreibt_nur_in_den_ausgabeordner(self):
        with tempfile.TemporaryDirectory() as t:
            log = os.path.join(t, "c.md"); open(log, "w", encoding="utf-8").write(self.LOG)
            out = os.path.join(t, "feed")
            cmd = [sys.executable, os.path.join(HERE, "release.py"), "manifest", "--changelog", log, "--version", "0.2.0", "--out", out, "--yanked-file", os.path.join(t, "keine.txt")]
            r = subprocess.run(cmd, capture_output=True, text=True); self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
            self.assertEqual(sorted(os.listdir(out)), ["update.json"])
            first = json.load(open(os.path.join(out, "update.json"), encoding="utf-8")); self.assertEqual(first["sequence"], 1)
            r = subprocess.run(cmd + ["--previous", os.path.join(out, "update.json")], capture_output=True, text=True); self.assertEqual(r.returncode, 0)
            self.assertEqual(json.load(open(os.path.join(out, "update.json"), encoding="utf-8"))["sequence"], 2)

    @unittest.skipUnless(os.path.isfile(os.path.join(HERE, "..", "release", "CHANGELOG.public.md")), "release/CHANGELOG.public.md gibt es nur im Entwicklungs-Repository")
    def test_echtes_aenderungsprotokoll(self):
        with tempfile.TemporaryDirectory() as t:
            r = subprocess.run([sys.executable, os.path.join(HERE, "release.py"), "manifest", "--out", t], capture_output=True, text=True)
            self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
            self.assertEqual(release.validate_feed(json.load(open(os.path.join(t, "update.json"), encoding="utf-8"))), [])


if __name__ == "__main__":
    if any(a in ("-h", "--help") for a in sys.argv[1:]):
        print(__doc__)
        sys.exit(0)
    unittest.main()
