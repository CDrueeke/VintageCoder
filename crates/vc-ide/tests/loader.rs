// SPDX-License-Identifier: GPL-3.0-or-later
//! DATA-Loader (`#include … loader`) im Build und im Export-Dialog: DATA gegen Mediendaten, Planer, Meldungen, Zeilenherkunft.
//! Die Prüfung in VICE (x64sc) läuft nur mit `VC_EMU_TESTS=1` (öffnet ein Fenster):
//! `VC_EMU_TESTS=1 cargo test -p vc-ide --test loader -- --nocapture --test-threads=1`
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use vc_basic::loader::{Content, Options};
use vc_emu::{Backend, Vice};
use vc_ide::build::{build, Ctx};
use vc_ide::loaderdlg::{self, Medium};

fn repo() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..") }
fn data() -> PathBuf { repo().join("data") }
const MEDIA: [(&str, &str); 3] = [("sprite_demo", "hero.vcsprite"), ("gfx_demo", "font.vcchar"), ("gfx_demo", "title.vcscreen")];

/// Projekt mit den drei Beispielmedien unter `graphics/`
fn proj(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("vc-loader-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("graphics")).unwrap();
    for (demo, f) in MEDIA { std::fs::copy(repo().join(format!("testdata/beispiele/c64/{demo}/graphics/{f}")), d.join("graphics").join(f)).unwrap(); }
    d
}
fn run(d: &Path, f: &str, t: &str) -> serde_json::Value { build(&Ctx { root: d, data: &data() }, f, Some(t)).unwrap() }
fn put(d: &Path, f: &str, text: &str) { std::fs::write(d.join(f), text).unwrap(); }
fn codes(v: &serde_json::Value) -> Vec<String> { v["diagnostics"].as_array().unwrap().iter().map(|x| x["code"].as_str().unwrap_or("").to_string()).collect() }

/// Die Bytes eines Mediums, wie sie im Speicher stehen sollen (in der Reihenfolge der Blöcke)
fn bytes(d: &Path, name: &str) -> Vec<Vec<u8>> {
    match vc_ide::basicmedia::loader_source(d, &data(), &d.join("graphics").join(name), "c64").unwrap().content {
        Content::Sprite { frames, .. } => vec![frames],
        Content::Charset { bytes, .. } => vec![bytes],
        Content::Screen { chars, attrs, .. } => vec![chars, attrs],
        Content::Pmg { players, .. } => players,
        Content::Palette { rgb } => vec![rgb],
        Content::Tiles { bytes, chars, attrs, .. } => vec![bytes, chars, attrs],
        Content::Song { .. } | Content::Play { .. } => vec![],
    }
}

/// `(Zeilennummer, Adresse der Zeile, Text)` eines C64-PRG; Tokens außer DATA bleiben als Byte stehen
fn lines(prg: &[u8]) -> Vec<(u16, u16, Vec<u8>)> {
    let load = u16::from_le_bytes([prg[0], prg[1]]);
    let (mut i, mut out) = (2usize, vec![]);
    while prg[i] != 0 || prg[i + 1] != 0 {
        let end = i + 4 + prg[i + 4..].iter().position(|b| *b == 0).unwrap();
        out.push((u16::from_le_bytes([prg[i + 2], prg[i + 3]]), load + i as u16 - 2, prg[i + 4..end].to_vec()));
        i = end + 1;
    }
    out
}

/// Alle DATA-Werte eines PRG in Programmreihenfolge
fn data_values(prg: &[u8]) -> Vec<u8> {
    lines(prg).iter().filter(|l| l.2.first() == Some(&0x83)).flat_map(|l| String::from_utf8_lossy(&l.2[1..]).split(',').filter_map(|v| v.trim().parse().ok()).collect::<Vec<u8>>()).collect()
}

/// Die eingetragenen DATA-Zeiger (`POKE 65,l: POKE 66,h`) zeigen auf das Nullbyte vor einer DATA-Zeile
fn pointers_hit_data(prg: &[u8]) -> usize {
    let all = lines(prg);
    let mut n = 0;
    for l in &all {
        let t = &l.2;
        if t.len() < 3 || t[0] != 0x97 || !t[1..].iter().any(|b| *b == b':') { continue; }
        let s: String = t.iter().map(|b| if *b == 0x97 { 'P' } else { *b as char }).collect();
        let Some(rest) = s.strip_prefix("P 65,").or_else(|| s.strip_prefix("P65,")) else { continue };
        let (lo, rest) = rest.split_once(':').unwrap();
        let hi = rest.trim().trim_start_matches('P').trim_start().strip_prefix("66,").unwrap();
        let target = lo.trim().parse::<u16>().unwrap() + 256 * hi.trim().parse::<u16>().unwrap();
        let line = all.iter().find(|x| x.1 == target + 1).unwrap_or_else(|| panic!("Zeiger ${target:04X} trifft keine Zeile"));
        assert_eq!(line.2.first(), Some(&0x83), "Zeiger ${target:04X} trifft keine DATA-Zeile");
        n += 1;
    }
    n
}

const ALL: &str = "GOSUB @load_hero\nGOSUB @load_font\nGOSUB @load_title\nGOSUB @show_title\nPOKE 828,123\n@w: GOTO @w\n#include \"graphics/hero.vcsprite\" loader\n#include \"graphics/font.vcchar\" loader\n#include \"graphics/title.vcscreen\" loader noactivate\n";

#[test]
fn build_haengt_loader_und_daten_an() {
    let d = proj("build");
    put(&d, "a.bas", ALL);
    let out = run(&d, "a.bas", "c64");
    assert_eq!(out["ok"], true, "{out}");
    let prg = std::fs::read(d.join("build/a.prg")).unwrap();
    let want: Vec<u8> = ["hero.vcsprite", "font.vcchar", "title.vcscreen"].iter().flat_map(|n| bytes(&d, n)).flatten().collect();
    assert_eq!(data_values(&prg), want, "DATA entspricht den Mediendaten");
    assert_eq!(pointers_hit_data(&prg), 3);
    let l = &out["loader"];
    assert_eq!(l["items"][0]["blocks"][0][0], 832, "Sprite im Kassettenpuffer: {l}");
    assert_eq!(l["items"][1]["blocks"][0][0], 0x3800, "Zeichensatz: {l}");
    assert_eq!(l["items"][2]["blocks"][0][0], 0xC000, "Bildschirm-Puffer: {l}");
    assert_eq!(l["protect"], 0x3800, "{l}");
    // erzeugter Block am Ende: erste Zeile ist das END nach der letzten Nutzerzeile
    let first = l["lines"][0].as_u64().unwrap();
    let all = lines(&prg);
    let i = all.iter().position(|x| x.0 as u64 == first).unwrap();
    assert_eq!(all[i - 1].2, vec![0x80], "END vor dem ersten Loader");
    std::fs::remove_dir_all(&d).ok();
}

#[test]
fn ein_sprite_braucht_keinen_schutz_und_nummerierte_programme_nutzen_line() {
    let d = proj("num");
    put(&d, "a.bas", "10 GOSUB load_hero_line\n20 END\n#include \"graphics/hero.vcsprite\" loader\n");
    let out = run(&d, "a.bas", "c64");
    assert_eq!(out["ok"], true, "{out}");
    assert!(out["loader"]["protect"].is_null(), "{out}");
    let prg = std::fs::read(d.join("build/a.prg")).unwrap();
    assert_eq!(pointers_hit_data(&prg), 1);
    std::fs::remove_dir_all(&d).ok();
}

#[test]
fn loader_neben_asm() {
    let d = proj("asm");
    put(&d, "code.asm", ".org asm_base\nstart: inc $02\n       rts\n");
    put(&d, "a.bas", "GOSUB @load_hero\nSYS asm.start\n#asm \"code.asm\"\n#include \"graphics/hero.vcsprite\" loader\n");
    let out = run(&d, "a.bas", "c64");
    assert_eq!(out["ok"], true, "{out}");
    assert_eq!(pointers_hit_data(&std::fs::read(d.join("build/a.prg")).unwrap()), 1);
    std::fs::remove_dir_all(&d).ok();
}

#[test]
fn ausgeschlossener_zweig_und_doppeltes_include() {
    let d = proj("if");
    put(&d, "a.bas", "PRINT 1\n#if SYSTEM_C128\n#include \"graphics/hero.vcsprite\" loader\n#endif\n");
    let out = run(&d, "a.bas", "c64");
    assert_eq!(out["ok"], true, "{out}");
    assert!(out["loader"].is_null(), "{out}");
    put(&d, "b.bas", "GOSUB @load_hero\n#include \"graphics/hero.vcsprite\" loader\n#include \"graphics/hero.vcsprite\" loader\n");
    assert_eq!(run(&d, "b.bas", "c64")["ok"], true);
    std::fs::remove_dir_all(&d).ok();
}

#[test]
fn meldungen() {
    let d = proj("err");
    put(&d, "text.bas", "PRINT 1\n");
    let one = |src: &str, sys: &str| { put(&d, "a.bas", src); let out = run(&d, "a.bas", sys); (codes(&out), out) };
    let hero = "#include \"graphics/hero.vcsprite\" loader\n";
    for (src, sys, code, line) in [
        ("PRINT 1\n#include \"graphics/hero.vcsprite\" loader at=$3001\n".to_string(), "c64", "B199", 2),
        ("#include \"graphics/hero.vcsprite\" loader fix\n".into(), "c64", "B197", 1),
        ("#include \"graphics/hero.vcsprite\" loader\n#include \"graphics/hero.vcsprite\" loader noactivate\n".into(), "c64", "B197", 2),
        ("#include \"text.bas\" loader\n".into(), "c64", "B197", 1),
        ("#include \"graphics/title.vcscreen\" loader at=$C000\n".into(), "c64", "B199", 1),
        (format!("PRINT 1\n{hero}"), "atari8", "B193", 2),
    ] {
        let (c, out) = one(&src, sys);
        assert_eq!(out["ok"], false, "{src} {sys}: {out}");
        assert_eq!(c, vec![code.to_string()], "{src} {sys}: {out}");
        assert_eq!(out["diagnostics"][0]["line"], line, "{src}: {out}");
    }
    // Programm reicht samt DATA ins Ziel
    let gross: String = (0..1200).map(|i| format!("PRINT \"ZEILE {i:04} XXXXXXXXXX\"\n")).collect();
    let (c, out) = one(&format!("{gross}#include \"graphics/font.vcchar\" loader\n"), "c64");
    assert_eq!(out["ok"], false, "{out}");
    assert!(c.contains(&"B199".to_string()), "{out}");
    // PET: noch kein Loader (keine geprüften Zahlen)
    put(&d, "graphics/pet.vcchar", &format!(r#"{{"format":1,"kind":"charset","profile":"pet.char.hires","name":"pet","frames":[{}]}}"#, vec![format!(r#"{{"rows":[{}]}}"#, vec![r#""00000000""#; 8].join(",")); 256].join(",")));
    let (c, out) = one("#include \"graphics/pet.vcchar\" loader\n", "pet");
    assert_eq!(c, vec!["B198".to_string()], "{out}");
    // eigene Variable ZAHL: Warnung an ihrer Zeile
    let (c, out) = one(&format!("GOSUB @load_hero\nZAHL=1: PRINT \"za\"\n{hero}"), "c64");
    assert_eq!(out["ok"], true, "{out}");
    assert_eq!(c, vec!["B200".to_string()], "{out}");
    assert_eq!(out["diagnostics"][0]["line"], 2, "{out}");
    std::fs::remove_dir_all(&d).ok();
}

#[test]
fn export_dialog_texte_und_belegung() {
    let d = proj("dlg");
    let data = data();
    let text = std::fs::read_to_string(d.join("graphics/hero.vcsprite")).unwrap();
    let m = Medium { root: &d, data: &data, rel: "graphics/hero.vcsprite", text: &text };
    assert_eq!(loaderdlg::unavailable(&m, None), None);
    let o = Options { at: None, activate: true };
    assert_eq!(loaderdlg::include_line(&m, "src/main.bas", &o).unwrap(), ("#include \"../graphics/hero.vcsprite\" loader".into(), "GOSUB @load_hero".into()));
    let (line, _) = loaderdlg::include_line(&m, "main.bas", &Options { at: Some(0x340), activate: false }).unwrap();
    assert_eq!(line, "#include \"graphics/hero.vcsprite\" loader at=$0340 noactivate");
    let copy = loaderdlg::copy_text(&m, None, "", &o).unwrap();
    assert!(copy.starts_with("END\n@load_hero:\n") && copy.contains("READ ZS$") && copy.contains("DATA \"@load_hero\""), "{copy}");
    assert!(loaderdlg::copy_text(&m, None, "a b", &o).is_err());
    // Belegung: ohne Zieldatei geschätzt, mit Zieldatei der echte Zuwachs; vorhandene Zeile zählt nicht doppelt
    let alone = loaderdlg::occupancy(&m, None, None, &o).unwrap();
    assert!(alone.estimated && alone.report.growth > 200 && alone.report.protect.is_none(), "{alone:?}");
    put(&d, "main.bas", "PRINT 1\n");
    let with = loaderdlg::occupancy(&m, Some("main.bas"), Some("GOSUB @load_hero\n#include \"graphics/hero.vcsprite\" loader\n"), &o);
    let with = with.unwrap();
    assert!(!with.estimated && with.report.growth > 200, "{with:?}");
    assert_eq!(loaderdlg::ranges(&with.report), vec!["$0340–$03BF".to_string()]);
    let card = loaderdlg::hover_card(&d, &data, "main.bas", "PRINT 1\n#include \"graphics/hero.vcsprite\" loader\n", 1).unwrap();
    assert!(card.contains("$0340") && card.contains("GOSUB @load_hero"), "{card}");
    // die Karte steht auf der ganzen Zeile, auch auf dem Pfad
    let r = vc_ide::basicinfo::Req { root: &d, data: &data, rel: "main.bas", text: "PRINT 1\n#include \"graphics/hero.vcsprite\" loader\n" };
    assert!(vc_ide::basicinfo::hover(&r, 1, 15).unwrap().0.contains("$0340"));
    assert!(vc_ide::basicinfo::hover(&r, 0, 1).map_or(true, |h| !h.0.contains("$0340")));
    // VC-20 mit 8 KB: eigener Zeichensatz gesperrt, mit Grund
    put(&d, "v.vcprj", r#"{"format":1,"project":{"name":"v"},"targets":[{"id":"vic20","system":"vic20","memory":"8k"}]}"#);
    let font = std::fs::read_to_string(d.join("graphics/font.vcchar")).unwrap();
    let f = Medium { root: &d, data: &data, rel: "graphics/font.vcchar", text: &font };
    assert!(loaderdlg::unavailable(&f, None).is_some());
    std::fs::remove_dir_all(&d).ok();
}

#[test]
fn testprogramm_baut() {
    let d = proj("test");
    let data = data();
    for name in ["hero.vcsprite", "font.vcchar", "title.vcscreen"] {
        let text = std::fs::read_to_string(d.join("graphics").join(name)).unwrap();
        let rel = format!("graphics/{name}");
        let m = Medium { root: &d, data: &data, rel: &rel, text: &text };
        for activate in [true, false] {
            put(&d, "t.bas", &loaderdlg::test_program(&m, "t.bas", &Options { at: None, activate }).unwrap());
            let out = run(&d, "t.bas", "c64");
            assert_eq!(out["ok"], true, "{name}: {out}");
        }
    }
    std::fs::remove_dir_all(&d).ok();
}

// ---------------------------------------------------------------- VICE

/// Startet `build/<stem>.prg` in x64sc, wartet auf die Marke 123 in Zelle 828 und gibt den angehaltenen Emulator zurück
fn start(d: &Path, stem: &str) -> Vice {
    let prg = d.join(format!("build/{stem}.prg"));
    let args: Vec<String> = ["-warp", "+sound", "-minimized"].iter().map(|s| s.to_string()).collect();
    let mut v = Vice::launch_with("x64sc", prg.to_str().unwrap(), None, &args).expect("VICE starten");
    let end = Instant::now() + Duration::from_secs(90);
    loop {
        std::thread::sleep(Duration::from_millis(500));
        if v.read_mem(828, 1).unwrap()[0] == 123 { return v; }
        assert!(Instant::now() < end, "{stem}: Programm nicht fertig");
        v.cont().unwrap();
    }
}

/// Speicherinhalt, Farb-RAM und VIC-Register nach dem Laden
fn check_memory(v: &mut Vice, d: &Path) {
    let hero = &bytes(d, "hero.vcsprite")[0];
    assert_eq!(&v.read_mem(832, hero.len()).unwrap(), hero, "Sprite");
    assert_eq!(&v.read_mem(0x3800, 2048).unwrap(), &bytes(d, "font.vcchar")[0], "Zeichensatz");
    let title = bytes(d, "title.vcscreen");
    assert_eq!(&v.read_mem(1024, 1000).unwrap(), &title[0], "Bildschirm");
    let colors: Vec<u8> = v.read_mem(0xD800, 1000).unwrap().iter().map(|c| c & 15).collect();
    assert_eq!(colors, title[1].iter().map(|c| c & 15).collect::<Vec<_>>(), "Farb-RAM");
    assert_eq!(v.read_mem(2040, 1).unwrap()[0], 13, "Sprite-Pointer");
    assert_eq!(v.read_mem(0xD015, 1).unwrap()[0] & 1, 1, "Sprite eingeschaltet");
    assert_eq!(v.read_mem(0xD018, 1).unwrap()[0] & 0x0E, 0x0E, "Zeichensatz eingeschaltet");
    assert_eq!(v.read_mem(56, 1).unwrap()[0], 0x38, "Speicherschutz");
}

#[test]
fn vice_build_und_kopie_laden_dieselben_bytes() {
    if std::env::var_os("VC_EMU_TESTS").is_none() { eprintln!("übersprungen (VC_EMU_TESTS=1 setzen)"); return; }
    let d = proj("vice");
    // aus dem Build: DATA-Zeiger gesetzt; eigene DATA davor bleiben lesbar (RESTORE nach dem Laden)
    put(&d, "a.bas", &format!("READ A\nGOSUB @load_hero\nGOSUB @load_font\nGOSUB @load_title\nGOSUB @show_title\nREAD B: A$=\"AB\"+\"CD\": IF A=7 AND B=7 AND A$=\"ABCD\" THEN POKE 828,123\n@w: GOTO @w\nDATA 7\n{}", &ALL[ALL.find("#include").unwrap()..]));
    let out = run(&d, "a.bas", "c64");
    assert_eq!(out["ok"], true, "{out}");
    let mut v = start(&d, "a");
    check_memory(&mut v, &d);
    v.stop();
    // in den Quelltext kopiert: Marke suchen, hinter fremden DATA-Zeilen
    let data = data();
    let mut src = String::from("GOSUB @load_hero\nGOSUB @load_font\nGOSUB @load_title\nGOSUB @show_title\nPOKE 828,123\n@w: GOTO @w\nDATA 1,2,3\n");
    let mut blocks = String::new();
    for name in ["hero.vcsprite", "font.vcchar", "title.vcscreen"] {
        let text = std::fs::read_to_string(d.join("graphics").join(name)).unwrap();
        let rel = format!("graphics/{name}");
        let m = Medium { root: &d, data: &data, rel: &rel, text: &text };
        let t = loaderdlg::copy_text(&m, None, "", &Options { at: None, activate: name != "title.vcscreen" }).unwrap();
        blocks.push_str(t.strip_prefix("END\n").unwrap());
    }
    src.push_str(&blocks);
    put(&d, "k.bas", &src);
    let out = run(&d, "k.bas", "c64");
    assert_eq!(out["ok"], true, "{out}");
    let mut v = start(&d, "k");
    // einzeln kopiert kennt jeder Block nur sein Medium: der Schutz gilt ab dem Zeichensatz
    check_memory(&mut v, &d);
    v.stop();
    std::fs::remove_dir_all(&d).ok();
}

/// Kacheln (S6): Screen-Bank = Zeichensatz und erster Screen in einem Loader; Kachelsatz allein = nur der Zeichensatz
#[test]
fn kacheln_laden_zeichensatz_und_screen() {
    let d = proj("tiles");
    for f in ["level.vcscreen", "level_tiles.vctiles"] { std::fs::copy(repo().join(format!("testdata/beispiele/c64/gfx_demo/graphics/{f}")), d.join("graphics").join(f)).unwrap(); }
    put(&d, "a.bas", "GOSUB @load_level\n@w: GOTO @w\n#include \"graphics/level.vcscreen\" loader\n");
    let out = run(&d, "a.bas", "c64");
    assert_eq!(out["ok"], true, "{out}");
    let prg = std::fs::read(d.join("build/a.prg")).unwrap();
    let parts = bytes(&d, "level.vcscreen");
    assert_eq!(parts[1].len(), 40 * 24);
    assert_eq!(parts[2].len(), 40 * 24, "Farbe je Zelle (colorMode tile)");
    assert_eq!(data_values(&prg), parts.concat(), "DATA = Zeichensatz, Zeichen, Farben");
    assert_eq!(pointers_hit_data(&prg), 1);
    let it = &out["loader"]["items"][0];
    assert_eq!(it["kind"], "tiles", "{it}");
    assert_eq!(it["blocks"][0][0], 0x3800, "Zeichensatz: {it}");
    assert_eq!(it["blocks"][1][0], 0x400, "Bildschirm: {it}");
    assert_eq!(it["blocks"][2][0], 0xD800, "Farb-RAM: {it}");
    assert_eq!(out["loader"]["protect"], 0x3800);
    // Kachelsatz allein: nur der Zeichensatz
    let t = vc_ide::basicmedia::loader_source(&d, &data(), &d.join("graphics/level_tiles.vctiles"), "c64").unwrap();
    assert!(matches!(&t.content, Content::Charset { bytes, .. } if bytes == &parts[0]), "{:?}", t.content.kind());
    // nur laden: Puffer statt Bildschirm
    put(&d, "b.bas", "GOSUB @load_level\nGOSUB @show_level\n@w: GOTO @w\n#include \"graphics/level.vcscreen\" loader noactivate\n");
    let out = run(&d, "b.bas", "c64");
    assert_eq!(out["ok"], true, "{out}");
    assert_eq!(out["loader"]["items"][0]["blocks"][1][0], 0xC000, "Puffer: {out}");
    std::fs::remove_dir_all(&d).ok();
}

/// Songs (S7): C64-Tracker-Lied als Maschinencode im Puffer (`$C000`), `SYS` startet es; DATA = übersetzte Bytes
#[test]
fn tracker_lied_wird_uebersetzt_und_geladen() {
    let d = proj("song");
    std::fs::copy(repo().join("examples/c64/musik/music/tune.vcsong"), d.join("graphics/tune.vcsong")).unwrap();
    put(&d, "a.bas", "GOSUB @load_tune\n@w: GOTO @w\n#include \"graphics/tune.vcsong\" loader\n");
    let out = run(&d, "a.bas", "c64");
    assert_eq!(out["ok"], true, "{out}");
    let Content::Song { asm } = vc_ide::basicmedia::loader_source(&d, &data(), &d.join("graphics/tune.vcsong"), "c64").unwrap().content else { panic!("kein Lied") };
    let want = (asm.assemble)(0xC000).unwrap();
    assert_eq!(want.len(), asm.size);
    let prg = std::fs::read(d.join("build/a.prg")).unwrap();
    assert_eq!(data_values(&prg), want, "DATA = übersetzter Block");
    let it = &out["loader"]["items"][0];
    assert_eq!(it["kind"], "song", "{it}");
    assert_eq!(it["blocks"][0][0], 0xC000, "{it}");
    assert!(out["loader"]["protect"].is_null(), "freies RAM ohne Schutz: {out}");
    // an anderer Adresse neu übersetzt
    put(&d, "b.bas", "GOSUB @load_tune\nGOSUB @show_tune\n@w: GOTO @w\n#include \"graphics/tune.vcsong\" loader at=$C800 noactivate\n");
    let out = run(&d, "b.bas", "c64");
    assert_eq!(out["ok"], true, "{out}");
    let prg = std::fs::read(d.join("build/b.prg")).unwrap();
    assert_eq!(data_values(&prg), (asm.assemble)(0xC800).unwrap());
    assert_ne!((asm.assemble)(0xC800).unwrap(), want, "Sprünge und Zeiger hängen von der Adresse ab");
    std::fs::remove_dir_all(&d).ok();
}

/// Songs (S7) in VICE: der Block steht bei `$C000`, `SYS` hängt den Rasterinterrupt ein, BASIC läuft danach weiter
#[test]
fn vice_tracker_lied_laeuft_im_interrupt() {
    if std::env::var_os("VC_EMU_TESTS").is_none() { eprintln!("übersprungen (VC_EMU_TESTS=1 setzen)"); return; }
    let d = proj("vice-song");
    std::fs::copy(repo().join("examples/c64/musik/music/tune.vcsong"), d.join("graphics/tune.vcsong")).unwrap();
    put(&d, "a.bas", "GOSUB @load_tune\nPOKE 828,123\n@w: GOTO @w\n#include \"graphics/tune.vcsong\" loader\n");
    assert_eq!(run(&d, "a.bas", "c64")["ok"], true);
    let Content::Song { asm } = vc_ide::basicmedia::loader_source(&d, &data(), &d.join("graphics/tune.vcsong"), "c64").unwrap().content else { panic!() };
    let mut v = start(&d, "a");
    // Der Anfang (Einsprung) steht unverändert da; die Spielroutine schreibt sich beim Start selbst um (Adressen in ihren Befehlen) und
    // ändert beim Spielen ihren Zustand, deshalb gibt es keinen Gesamtvergleich
    let want = (asm.assemble)(0xC000).unwrap();
    assert_eq!(v.read_mem(0xC000, 48).unwrap(), want[..48], "Einsprung im Speicher");
    let vec = v.read_mem(0x0314, 2).unwrap();
    let irq = u16::from_le_bytes([vec[0], vec[1]]) as usize;
    assert!((0xC000..0xC000 + asm.size).contains(&irq), "IRQ-Vektor ${irq:04X} liegt im Block");
    assert_eq!(v.read_mem(0xD01A, 1).unwrap()[0] & 1, 1, "Rasterinterrupt freigegeben");
    v.stop();
    std::fs::remove_dir_all(&d).ok();
}
