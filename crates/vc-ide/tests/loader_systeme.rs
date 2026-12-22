// SPDX-License-Identifier: GPL-3.0-or-later
//! DATA-Loader je System (Schritt S4, Messungen `docs/data-loader-s4.md`): Build mit `#include … loader`, DATA gegen Mediendaten, Planer
//! und Meldungen; in VICE Speicher, Register und Schutz. Die Emulatorprüfungen laufen nur mit `VC_EMU_TESTS=1` (öffnen Fenster):
//! `VC_EMU_TESTS=1 cargo test -p vc-ide --test loader_systeme -- --nocapture --test-threads=1`
//! `VC_SHOT=<ordner>` legt dabei je Lauf ein Bild ab.
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use vc_basic::loader::Content;
use vc_emu::{Backend, Vice};
use vc_ide::build::{build, Ctx};

fn repo() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..") }
fn data() -> PathBuf { repo().join("data") }
fn run(d: &Path, f: &str, t: &str) -> serde_json::Value { build(&Ctx { root: d, data: &data() }, f, Some(t)).unwrap() }
fn put(d: &Path, f: &str, text: &str) { std::fs::write(d.join(f), text).unwrap(); }
fn codes(v: &serde_json::Value) -> Vec<String> { v["diagnostics"].as_array().unwrap().iter().map(|x| x["code"].as_str().unwrap_or("").to_string()).collect() }

/// Zeilen eines Frames mit erkennbarem Muster
fn frame(seed: usize, rows: usize) -> String {
    let r: Vec<String> = (0..rows).map(|y| format!("\"{}\"", (0..8).map(|x| if (seed * 7 + y * 3 + x) % 5 < 2 { '1' } else { '0' }).collect::<String>())).collect();
    format!("{{\"rows\":[{}]}}", r.join(","))
}

fn charset(name: &str, profile: &str, count: usize) -> String {
    let frames: Vec<String> = (0..count).map(|i| frame(i, 8)).collect();
    format!("{{\"format\":1,\"kind\":\"charset\",\"profile\":\"{profile}\",\"name\":\"{name}\",\"frames\":[{}]}}", frames.join(","))
}

/// Zeichen `(x + y) % 64`, Farben `x % 16` (nur mit `colors`)
fn screen(name: &str, profile: &str, cols: usize, rows: usize, colors: bool) -> String {
    let grid = |f: &dyn Fn(usize, usize) -> usize| (0..rows).map(|y| format!("[{}]", (0..cols).map(|x| f(x, y).to_string()).collect::<Vec<_>>().join(","))).collect::<Vec<_>>().join(",");
    let attrs = if colors { format!(",\"attrs\":[{}]", grid(&|x, _| 1 + x % 15)) } else { String::new() };
    format!("{{\"format\":1,\"kind\":\"screen\",\"profile\":\"{profile}\",\"name\":\"{name}\",\"chars\":[{}]{attrs}}}", grid(&|x, y| (x + y) % 64))
}

fn proj(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("vc-loadersys-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("graphics")).unwrap();
    d
}

/// Projekt mit einem System und Speicherausbau
fn project(d: &Path, system: &str, memory: Option<&str>) {
    let mem = memory.map(|m| format!(",\"memory\":\"{m}\"")).unwrap_or_default();
    put(d, "p.vcprj", &format!("{{\"format\":1,\"project\":{{\"name\":\"p\"}},\"targets\":[{{\"id\":\"{system}\",\"system\":\"{system}\"{mem}}}]}}"));
}

fn hero(d: &Path) {
    std::fs::copy(repo().join("testdata/beispiele/c64/sprite_demo/graphics/hero.vcsprite"), d.join("graphics/hero.vcsprite")).unwrap();
}

/// Bytes eines Mediums in der Reihenfolge seiner Blöcke
fn bytes(d: &Path, name: &str, system: &str) -> Vec<Vec<u8>> {
    match vc_ide::basicmedia::loader_source(d, &data(), &d.join("graphics").join(name), system).unwrap().content {
        Content::Sprite { frames, .. } => vec![frames],
        Content::Charset { bytes, .. } => vec![bytes],
        Content::Screen { chars, attrs, .. } => vec![chars, attrs],
        Content::Pmg { players, .. } => players,
        Content::Palette { rgb } => vec![rgb],
        Content::Tiles { bytes, chars, attrs, .. } => vec![bytes, chars, attrs],
        Content::Song { .. } | Content::Play { .. } => vec![],
    }
}

/// Alle DATA-Werte eines Commodore-PRG in Programmreihenfolge (BASIC ab `$1001`, `$1C01` …)
fn data_values(prg: &[u8]) -> Vec<u8> {
    let (mut i, mut out) = (2usize, vec![]);
    while prg[i] != 0 || prg[i + 1] != 0 {
        let end = i + 4 + prg[i + 4..].iter().position(|b| *b == 0).unwrap();
        let line = &prg[i + 4..end];
        if line.first() == Some(&0x83) { out.extend(String::from_utf8_lossy(&line[1..]).split(',').filter_map(|v| v.trim().parse::<u8>().ok())); }
        i = end + 1;
    }
    out
}

fn ok(d: &Path, f: &str, t: &str) -> serde_json::Value {
    let out = run(d, f, t);
    assert_eq!(out["ok"], true, "{t}: {out}");
    out
}

// ---------------------------------------------------------------- VICE

struct Cbm { prog: &'static str, args: &'static [&'static str], mark: u16 }
const C128: Cbm = Cbm { prog: "x128", args: &[], mark: 0x0B00 };
const PLUS4: Cbm = Cbm { prog: "xplus4", args: &["-model", "plus4pal"], mark: 0x0333 };
const C16: Cbm = Cbm { prog: "xplus4", args: &["-model", "c16pal"], mark: 0x0333 };
const VIC: Cbm = Cbm { prog: "xvic", args: &["-memory", "none"], mark: 0x033C };
const VIC3K: Cbm = Cbm { prog: "xvic", args: &["-memory", "3k"], mark: 0x033C };
const VIC8K: Cbm = Cbm { prog: "xvic", args: &["-memory", "8k"], mark: 0x033C };
const VIC16K: Cbm = Cbm { prog: "xvic", args: &["-memory", "16k"], mark: 0x033C };
const VIC24K: Cbm = Cbm { prog: "xvic", args: &["-memory", "24k"], mark: 0x033C };
const VIC35K: Cbm = Cbm { prog: "xvic", args: &["-memory", "all"], mark: 0x033C };

fn emu() -> bool {
    let an = std::env::var_os("VC_EMU_TESTS").is_some();
    if !an { eprintln!("übersprungen (VC_EMU_TESTS=1 setzen)"); }
    an
}

/// Ende jedes Programms: Zeichenketten und ein Feld (Schutzprobe), Marke, Schleife
fn tail(s: &Cbm) -> String { format!("Q$=\"\": FOR Q=1 TO 40: Q$=Q$+\"X\": NEXT Q: DIM QF(20): POKE {},123\n@w: GOTO @w\n", s.mark) }

fn start(d: &Path, stem: &str, s: &Cbm) -> Vice {
    let prg = d.join(format!("build/{stem}.prg"));
    let mut args: Vec<String> = ["-warp", "+sound", "-minimized"].iter().map(|a| a.to_string()).collect();
    args.extend(s.args.iter().map(|a| a.to_string()));
    let mut v = Vice::launch_with(s.prog, prg.to_str().unwrap(), None, &args).expect("VICE starten");
    let end = Instant::now() + Duration::from_secs(60);
    loop {
        std::thread::sleep(Duration::from_millis(500));
        if v.read_mem(s.mark, 1).unwrap()[0] == 123 { break; }
        if Instant::now() >= end {
            shot(&mut v, stem);
            let screen = match (s.prog, s.args.last()) { ("x128", _) => 0x0400, ("xplus4", _) => 0x0C00, (_, Some(&"8k" | &"16k" | &"24k" | &"all")) => 0x1000, _ => 0x1E00 };
            let text: String = v.read_mem(screen, 506).unwrap().iter().map(|c| match c & 0x7F { x @ 1..=26 => (b'A' + x - 1) as char, x @ 32..=63 => x as char, _ => '.' }).collect();
            panic!("{stem}: Programm nicht fertig\n{text}");
        }
        v.cont().unwrap();
    }
    shot(&mut v, stem);
    v
}

fn shot(v: &mut Vice, stem: &str) {
    let Some(dir) = std::env::var_os("VC_SHOT") else { return };
    v.cont().unwrap();
    std::thread::sleep(Duration::from_millis(1500));
    if let Ok(f) = v.grab_frame() {
        if let Some(img) = image::RgbaImage::from_raw(f.width as u32, f.height as u32, f.rgba) { let _ = img.save(Path::new(&dir).join(format!("{stem}.png"))); }
    }
}

fn mem(v: &mut Vice, a: usize, n: usize) -> Vec<u8> { v.read_mem(a as u16, n).unwrap() }
/// Register und Farb-RAM: was die CPU sieht, hängt auf C128 und TED vom Moment des Anhaltens ab
fn io(v: &mut Vice, a: usize, n: usize) -> Vec<u8> { v.read_space("io", a as u16, n).unwrap() }
fn byte(v: &mut Vice, a: usize) -> u8 { if (0xD000..0xE000).contains(&a) || (0xFF00..=0xFFFF).contains(&a) { io(v, a, 1)[0] } else { mem(v, a, 1)[0] } }

// ---------------------------------------------------------------- C128

#[test]
fn c128_sprite_zeichensatz_bildschirm() {
    let d = proj("c128");
    hero(&d);
    put(&d, "graphics/font.vcchar", &charset("font", "c64.char.hires", 256));
    put(&d, "graphics/bild.vcscreen", &screen("bild", "c64.screen.text", 40, 25, true));
    let src = format!("READ A\nGOSUB @load_font\nGOSUB @load_bild\nGOSUB @load_hero\nGOSUB @show_font\nREAD B\n{}DATA 7,8\n#include \"graphics/font.vcchar\" loader\n#include \"graphics/bild.vcscreen\" loader\n#include \"graphics/hero.vcsprite\" loader\n", tail(&C128));
    put(&d, "a.bas", &src);
    let out = ok(&d, "a.bas", "c128");
    let want: Vec<u8> = [bytes(&d, "font.vcchar", "c128"), bytes(&d, "bild.vcscreen", "c128"), bytes(&d, "hero.vcsprite", "c128")].concat().concat();
    let prg = std::fs::read(d.join("build/a.prg")).unwrap();
    assert_eq!(data_values(&prg), [vec![7, 8], want].concat());
    assert_eq!(out["loader"]["protect"], 0x1C00, "{out}");
    assert_eq!(out["loader"]["items"][0]["blocks"][0][0], 0x3800, "{out}");
    assert_eq!(out["loader"]["items"][2]["blocks"][0][0], 0x0E00, "Sprite ohne Schutz: {out}");
    if !emu() { return; }
    let mut v = start(&d, "a", &C128);
    assert_eq!(mem(&mut v, 0x3800, 2048), bytes(&d, "font.vcchar", "c128")[0], "Zeichensatz");
    let s = bytes(&d, "bild.vcscreen", "c128");
    assert_eq!(mem(&mut v, 0x0400, 1000), s[0], "Bildschirm");
    assert_eq!(io(&mut v, 0xD800, 1000).iter().map(|c| c & 15).collect::<Vec<_>>(), s[1].iter().map(|c| c & 15).collect::<Vec<_>>(), "Farb-RAM");
    assert_eq!(mem(&mut v, 0x0E00, 128), bytes(&d, "hero.vcsprite", "c128")[0], "Sprite");
    assert_eq!(byte(&mut v, 2040), 56, "Sprite-Zeiger");
    assert_eq!(byte(&mut v, 0x0A2C) & 0x0E, 0x0E, "Zeichensatz");
    assert_eq!(byte(&mut v, 0xD018) & 0x0E, 0x0E, "VIC liest $3800");
    assert_eq!(byte(&mut v, 0xD015) & 1, 1, "Sprite an");
    assert_eq!((byte(&mut v, 0xD000), byte(&mut v, 0xD001)), (160, 120), "MOVSPR");
    assert_eq!(byte(&mut v, 46), 0x40, "Programm ab $4001");
    v.stop();
    std::fs::remove_dir_all(&d).ok();
}

// ---------------------------------------------------------------- Plus/4 und C16

fn ted_media(d: &Path) {
    put(d, "graphics/font.vcchar", &charset("font", "plus4.char.hires", 256));
    put(d, "graphics/bild.vcscreen", &screen("bild", "plus4.screen.text", 40, 24, false));
}

fn ted(tag: &str, s: &Cbm, memory: &str) {
    let d = proj(tag);
    ted_media(&d);
    project(&d, "plus4", Some(memory));
    let small = memory == "16k";
    let (call, inc) = if small { ("", "") } else { ("GOSUB @load_bild\n", "#include \"graphics/bild.vcscreen\" loader\n") };
    let src = format!("SCNCLR\nREAD A\nGOSUB @load_font\n{call}READ B\nIF A<>7 OR B<>7 THEN STOP\n{}DATA 7,8\n#include \"graphics/font.vcchar\" loader\n{inc}", tail(s));
    put(&d, "a.bas", &src);
    let out = ok(&d, "a.bas", "plus4");
    assert_eq!(out["loader"]["protect"], if small { 0x3800 } else { 0x1800 }, "{out}");
    if !emu() { return; }
    let mut v = start(&d, "a", s);
    assert_eq!(mem(&mut v, 0x3800, 2048), bytes(&d, "font.vcchar", "plus4")[0], "Zeichensatz bleibt nach Zeichenketten und Feld heil");
    if !small { assert_eq!(mem(&mut v, 0x0C00, 960), bytes(&d, "bild.vcscreen", "plus4")[0], "Bildschirm"); }
    assert_eq!(byte(&mut v, 0xFF13) & 0xFC, 0x38, "Zeichensatzzeiger");
    assert_eq!(byte(&mut v, 0xFF12) & 4, 0, "aus dem RAM");
    assert_eq!(byte(&mut v, 0xFF07) & 0x80, 0x80, "256 Zeichen");
    assert_eq!(byte(&mut v, if small { 56 } else { 44 }), if small { 0x38 } else { 0x40 }, "Schutz");
    v.stop();
    std::fs::remove_dir_all(&d).ok();
}

#[test]
fn plus4_zeichensatz_bildschirm() { ted("plus4", &PLUS4, "64k"); }
#[test]
fn c16_zeichensatz_bildschirm() { ted("c16", &C16, "16k"); }

// ---------------------------------------------------------------- VC-20

fn vic_media(d: &Path) {
    put(d, "graphics/font.vcchar", &charset("font", "vic20.char.hires", 256));
    put(d, "graphics/bild.vcscreen", &screen("bild", "vic20.screen.text", 22, 23, true));
}

fn vic(tag: &str, s: &Cbm, memory: &str) {
    let d = proj(tag);
    vic_media(&d);
    project(&d, "vic20", Some(memory));
    let expanded = !matches!(memory, "unexpanded" | "3k");
    let (screen_at, color) = if expanded { (0x1000, 0x9400) } else { (0x1E00, 0x9600) };
    // im Grundgerät passt neben dem Zeichensatz kein Bildschirm mehr
    let with_screen = memory != "unexpanded";
    let mut src = String::from("READ A\n");
    let mut inc = String::new();
    if !expanded { src.push_str("GOSUB @load_font\n"); inc.push_str("#include \"graphics/font.vcchar\" loader\n"); }
    if with_screen { src.push_str("GOSUB @load_bild\n"); inc.push_str("#include \"graphics/bild.vcscreen\" loader\n"); }
    src.push_str(&format!("READ B\nIF A<>7 OR B<>7 THEN STOP\n{}DATA 7,8\n{inc}", tail(s)));
    put(&d, "a.bas", &src);
    let out = ok(&d, "a.bas", "vic20");
    if !expanded {
        assert_eq!(out["loader"]["items"][0]["blocks"][0], serde_json::json!([0x1C00, 512]), "64 Zeichen: {out}");
        assert_eq!(out["loader"]["protect"], 0x1C00, "{out}");
    } else {
        assert!(out["loader"]["protect"].is_null(), "{out}");
    }
    if !emu() { return; }
    let mut v = start(&d, "a", s);
    let sc = bytes(&d, "bild.vcscreen", "vic20");
    if with_screen {
        assert_eq!(mem(&mut v, screen_at, 506), sc[0], "Bildschirm");
        assert_eq!(mem(&mut v, color, 506).iter().map(|c| c & 15).collect::<Vec<_>>(), sc[1].iter().map(|c| c & 15).collect::<Vec<_>>(), "Farb-RAM");
    }
    if !expanded {
        assert_eq!(mem(&mut v, 0x1C00, 512), bytes(&d, "font.vcchar", "vic20")[0][..512], "Zeichensatz bleibt nach Zeichenketten und Feld heil");
        assert_eq!(byte(&mut v, 0x9005) & 15, 15, "Zeichensatzzeiger");
        assert_eq!(byte(&mut v, 56), 0x1C, "Schutz");
    }
    v.stop();
    std::fs::remove_dir_all(&d).ok();
}

#[test]
fn vic20_ohne_erweiterung() { vic("vic", &VIC, "unexpanded"); }
#[test]
fn vic20_3k() { vic("vic3k", &VIC3K, "3k"); }
#[test]
fn vic20_8k_nur_bildschirm() { vic("vic8k", &VIC8K, "8k"); }
#[test]
fn vic20_ab_16k_nur_bildschirm() { vic("vic16k", &VIC16K, "16k"); vic("vic24k", &VIC24K, "24k"); vic("vic35k", &VIC35K, "35k"); }

/// Was nicht passt, meldet der Build mit den Zahlen
#[test]
fn zu_klein_wird_gemeldet() {
    for (tag, system, memory, profile, cols, rows) in [("klein-vic", "vic20", "unexpanded", "vic20.screen.text", 22, 23), ("klein-c16", "plus4", "16k", "plus4.screen.text", 40, 24)] {
        let d = proj(tag);
        put(&d, "graphics/font.vcchar", &charset("font", if system == "vic20" { "vic20.char.hires" } else { "plus4.char.hires" }, 256));
        put(&d, "graphics/bild.vcscreen", &screen("bild", profile, cols, rows, system == "vic20"));
        project(&d, system, Some(memory));
        put(&d, "a.bas", "#include \"graphics/font.vcchar\" loader\n#include \"graphics/bild.vcscreen\" loader\n");
        let out = run(&d, "a.bas", system);
        assert_eq!(codes(&out), vec!["B199".to_string()], "{out}");
        std::fs::remove_dir_all(&d).ok();
    }
}

#[test]
fn vic20_8k_zeichensatz_gesperrt() {
    let d = proj("vicerr");
    vic_media(&d);
    project(&d, "vic20", Some("8k"));
    put(&d, "a.bas", "#include \"graphics/font.vcchar\" loader\n");
    let out = run(&d, "a.bas", "vic20");
    assert_eq!(codes(&out), vec!["B198".to_string()], "{out}");
    std::fs::remove_dir_all(&d).ok();
}

// ---------------------------------------------------------------- nur laden (`noactivate`) und in den Quelltext kopiert

#[test]
fn c128_plus4_puffer_und_anzeigen() {
    for (tag, s, system, profile, rows, colors) in [("c128-puffer", &C128, "c128", "c64.screen.text", 25, true), ("plus4-puffer", &PLUS4, "plus4", "plus4.screen.text", 24, false)] {
        let d = proj(tag);
        put(&d, "graphics/bild.vcscreen", &screen("bild", profile, 40, rows, colors));
        let src = format!("SCNCLR\nGOSUB @load_bild\nSCNCLR\nGOSUB @show_bild\n{}#include \"graphics/bild.vcscreen\" loader noactivate\n", tail(s));
        put(&d, "a.bas", &src);
        let out = ok(&d, "a.bas", system);
        assert!(out["loader"]["items"][0]["blocks"][0][0].as_u64().unwrap() >= 0x2000, "{out}");
        if emu() {
            let mut v = start(&d, "a", s);
            let want = bytes(&d, "bild.vcscreen", system);
            assert_eq!(mem(&mut v, if system == "c128" { 0x0400 } else { 0x0C00 }, 40 * rows), want[0], "{system}: aus dem Puffer angezeigt");
            v.stop();
        }
        std::fs::remove_dir_all(&d).ok();
    }
}

/// Der in den Quelltext kopierte Text läuft wie der Build (VC-20: Marke suchen, C128/Plus/4: `RESTORE zeile`)
#[test]
fn kopierter_text_laeuft() {
    use vc_basic::loader::Options;
    for (s, system, media, memory, target, want_at) in [(&VIC, "vic20", "font.vcchar", Some("unexpanded"), "vic20", 0x1C00usize), (&C128, "c128", "font.vcchar", None, "c128", 0x3800), (&PLUS4, "plus4", "font.vcchar", Some("64k"), "plus4", 0x3800)] {
        let d = proj(&format!("kopie-{system}"));
        let profile = match system { "c128" => "c64.char.hires", "vic20" => "vic20.char.hires", _ => "plus4.char.hires" };
        put(&d, "graphics/font.vcchar", &charset("font", profile, 256));
        project(&d, target, memory);
        let text = std::fs::read_to_string(d.join("graphics").join(media)).unwrap();
        let data_dir = data();
        let m = vc_ide::loaderdlg::Medium { root: &d, data: &data_dir, rel: "graphics/font.vcchar", text: &text };
        let copy = vc_ide::loaderdlg::copy_text(&m, None, "", &Options::default()).unwrap();
        let body = copy.strip_prefix("END\n").unwrap();
        put(&d, "k.bas", &format!("GOSUB @load_font\n{}DATA 1,2,3\n{body}", tail(s)));
        ok(&d, "k.bas", system);
        if emu() {
            let mut v = start(&d, "k", s);
            let n = if system == "vic20" { 512 } else { 2048 };
            assert_eq!(mem(&mut v, want_at, n), bytes(&d, "font.vcchar", system)[0][..n], "{system}");
            v.stop();
        }
        std::fs::remove_dir_all(&d).ok();
    }
}

// ---------------------------------------------------------------- MEGA65 (Xemu)

/// Die Programme löschen am Ende den Bildschirm, sonst erkennt Xemu das `READY.` nicht.
/// Lädt `build/<stem>.prg` in Xemu (`-prg`, endet am `READY`) und liefert den Chip-RAM-Abzug; `None` ohne `VC_XEMU` und `VC_XEMU_ROM`.
/// Xemu bekommt einen eigenen Benutzerordner.
fn xemu(d: &Path, stem: &str) -> Option<Vec<u8>> {
    let (Some(exe), Some(rom)) = (std::env::var_os("VC_XEMU"), std::env::var_os("VC_XEMU_ROM")) else { eprintln!("übersprungen (VC_XEMU und VC_XEMU_ROM setzen)"); return None };
    let home = d.join("home");
    std::fs::create_dir_all(&home).unwrap();
    let dump = d.join(format!("{stem}.mem"));
    let mut c = std::process::Command::new(exe);
    c.env("HOME", &home).env_remove("XDG_DATA_HOME").args(["-besure", "-headless", "-testing", "-sleepless", "-rom"]).arg(rom).arg("-prg").arg(d.join(format!("build/{stem}.prg"))).args(["-prgmode", "65", "-prgexit", "-dumpmem"]).arg(&dump);
    if let Some(dir) = std::env::var_os("VC_SHOT") { c.arg("-screenshot").arg(Path::new(&dir).join(format!("{stem}.png"))); }
    let mut child = c.stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn().expect("Xemu starten");
    let end = Instant::now() + Duration::from_secs(90);
    while child.try_wait().unwrap().is_none() {
        if Instant::now() >= end { let _ = child.kill(); let _ = child.wait(); panic!("{stem}: Programm endet nicht"); }
        std::thread::sleep(Duration::from_millis(200));
    }
    Some(std::fs::read(&dump).expect("Speicherabzug"))
}

#[test]
fn mega65_sprite_zeichensatz_bildschirm_palette() {
    let d = proj("m65");
    hero(&d);
    put(&d, "graphics/font.vcchar", &charset("font", "c64.char.hires", 256));
    put(&d, "graphics/bild.vcscreen", &screen("bild", "mega65.screen.text", 40, 25, true));
    std::fs::copy(repo().join("testdata/beispiele/mega65/pal_demo/graphics/pal65.vcpal"), d.join("graphics/pal65.vcpal")).unwrap();
    // Rückleseproben nach Bank 4: Palette, Zeichensatzzeiger, Bildschirm (vor der Meldung `READY.`)
    let src = "READ A\nGOSUB @load_pal65\nGOSUB @load_font\nGOSUB @load_bild\nGOSUB @load_hero\nREAD B\nBANK 128\nFOR I=0 TO 767: POKE 262144+I,PEEK(268251392+I): NEXT\nPOKE 263000,PEEK(53352),PEEK(53353),PEEK(53354),PEEK(53269),PEEK(53248),PEEK(53249),A,B\nBANK 0: FOR I=0 TO 999: POKE 266240+I,PEEK(2048+I): NEXT: FOR I=0 TO 63: POKE 263168+I,PEEK(1536+I): NEXT: BANK 128\nFOR I=0 TO 999: POKE 264192+I,PEEK(267911168+I): NEXT\nPRINT CHR$(147);\nEND\nDATA 7,8\n#include \"graphics/pal65.vcpal\" loader\n#include \"graphics/font.vcchar\" loader\n#include \"graphics/bild.vcscreen\" loader\n#include \"graphics/hero.vcsprite\" loader\n";
    put(&d, "a.bas", src);
    let out = ok(&d, "a.bas", "mega65");
    assert_eq!(out["loader"]["protect"], 0x50000, "{out}");
    let Some(m) = xemu(&d, "a") else { return };
    let pal = &bytes(&d, "pal65.vcpal", "mega65")[0];
    assert_eq!(&m[0x40000..0x40000 + 768], &pal[..], "Palettenregister");
    assert_eq!(&m[0x40358..0x40360], &[0, 0, 5, 1, 160, 120, 7, 7], "Zeichensatzzeiger $50000, Sprite an bei 160/120, eigene DATA wieder von vorn");
    assert_eq!(&m[0x50000..0x50800], &bytes(&d, "font.vcchar", "mega65")[0][..], "Zeichensatz");
    let s = bytes(&d, "bild.vcscreen", "mega65");
    assert_eq!(&m[0x41000..0x41000 + 1000], &s[0][..], "Bildschirm in 40 Spalten");
    assert_eq!(m[0x40800..0x40800 + 1000].iter().map(|c| c & 15).collect::<Vec<_>>(), s[1].iter().map(|c| c & 15).collect::<Vec<_>>(), "Farb-RAM");
    let frames = &bytes(&d, "hero.vcsprite", "mega65")[0];
    let at = out["loader"]["items"][3]["blocks"][0][0].as_u64().unwrap() as usize;
    assert_eq!(&m[at..at + frames.len()], &frames[..], "alle Bilder");
    assert_eq!(&m[0x40400..0x40440], &frames[..64], "erstes Bild in den Sprite-Daten");
    std::fs::remove_dir_all(&d).ok();
}

/// `noactivate`: Bildschirm und Palette liegen in Bank 5 und werden erst beim Anzeigen kopiert
#[test]
fn mega65_puffer_und_anzeigen() {
    let d = proj("m65p");
    put(&d, "graphics/bild.vcscreen", &screen("bild", "mega65.screen.text", 40, 25, true));
    std::fs::copy(repo().join("testdata/beispiele/mega65/pal_demo/graphics/pal65.vcpal"), d.join("graphics/pal65.vcpal")).unwrap();
    let src = "GOSUB @load_pal65\nGOSUB @load_bild\nFOR I=0 TO 767: POKE 262144+I,PEEK(268251392+I): NEXT\nGOSUB @show_pal65\nGOSUB @show_bild\nBANK 128\nFOR I=0 TO 767: POKE 263168+I,PEEK(268251392+I): NEXT\nBANK 0: FOR I=0 TO 999: POKE 266240+I,PEEK(2048+I): NEXT: BANK 128\nPRINT CHR$(147);\nEND\n#include \"graphics/pal65.vcpal\" loader noactivate\n#include \"graphics/bild.vcscreen\" loader noactivate\n";
    put(&d, "a.bas", src);
    ok(&d, "a.bas", "mega65");
    let Some(m) = xemu(&d, "a") else { return };
    let pal = &bytes(&d, "pal65.vcpal", "mega65")[0];
    assert_ne!(&m[0x40000..0x40000 + 768], &pal[..], "noch nicht angezeigt");
    assert_eq!(&m[0x40400..0x40400 + 768], &pal[..], "nach @show_pal65");
    assert_eq!(&m[0x41000..0x41000 + 1000], &bytes(&d, "bild.vcscreen", "mega65")[0][..], "nach @show_bild");
    std::fs::remove_dir_all(&d).ok();
}

// ---------------------------------------------------------------- Lesezeit (`readUsPerByte`)

/// Misst den erzeugten Loader eines Zeichensatzes und gibt µs je Byte aus (Zeilen mit `S4`); die Werte stehen in `data/basic/loader/`
#[test]
fn lesezeit() {
    for (s, system, memory, n) in [(&C128, "c128", None, 2048u32), (&PLUS4, "plus4", Some("64k"), 2048), (&VIC, "vic20", Some("unexpanded"), 512)] {
        let d = proj(&format!("zeit-{system}"));
        let profile = match system { "c128" => "c64.char.hires", "vic20" => "vic20.char.hires", _ => "plus4.char.hires" };
        put(&d, "graphics/font.vcchar", &charset("font", profile, 256));
        if memory.is_some() { project(&d, system, memory); }
        let m = s.mark;
        put(&d, "a.bas", &format!("T=TI\nGOSUB @load_font\nD=TI-T\nPOKE {},D AND 255: POKE {},INT(D/256)\n{}#include \"graphics/font.vcchar\" loader\n", m + 1, m + 2, tail(s)));
        ok(&d, "a.bas", system);
        if emu() {
            let mut v = start(&d, "a", s);
            let t = mem(&mut v, m as usize + 1, 2);
            println!("S4 {system}: {n} Byte in {:.1} s = {} µs je Byte", (t[0] as f64 + 256.0 * t[1] as f64) / 60.0, (t[0] as u32 + 256 * t[1] as u32) as u64 * 1_000_000 / 60 / n as u64);
            v.stop();
        }
        std::fs::remove_dir_all(&d).ok();
    }
    // MEGA65: TI zählt Sekunden
    let d = proj("zeit-m65");
    put(&d, "graphics/font.vcchar", &charset("font", "c64.char.hires", 256));
    put(&d, "a.bas", "T=TI\nGOSUB @load_font\nD=INT((TI-T)*1000)\nBANK 128: POKE 263000,D AND 255,INT(D/256)\nPRINT CHR$(147);\nEND\n#include \"graphics/font.vcchar\" loader\n");
    ok(&d, "a.bas", "mega65");
    if let Some(m) = xemu(&d, "a") {
        let ms = m[263000] as u64 + 256 * m[263001] as u64;
        println!("S4 mega65: 2048 Byte in {ms} ms = {} µs je Byte", ms * 1000 / 2048);
    }
    std::fs::remove_dir_all(&d).ok();
}

// ---------------------------------------------------------------- Multicolor

fn mc_charset(profile: &str) -> String {
    let frame = "{\"rows\":[\"0123\",\"1230\",\"2301\",\"3012\",\"0123\",\"1230\",\"2301\",\"3012\"]}";
    format!("{{\"format\":1,\"kind\":\"charset\",\"profile\":\"{profile}\",\"name\":\"font\",\"colors\":{{\"mc1\":2,\"mc2\":5,\"fg\":6,\"bg\":3}},\"frames\":[{}]}}", vec![frame; 256].join(","))
}

/// Die Multicolor-Register stehen auch noch, nachdem der Bildschirm-Interrupt oft gelaufen ist
#[test]
fn multicolor_bleibt_eingestellt() {
    for (s, system, memory, regs) in [(&C128, "c128", None, &[(0xD016usize, 0x10u8, 0x10u8), (0xD018, 0xFE, 0x1E), (0xD022, 0x0F, 2), (0xD023, 0x0F, 5)][..]), (&PLUS4, "plus4", Some("64k"), &[(0xFF07, 0x90, 0x90), (0xFF16, 0x7F, 2), (0xFF17, 0x7F, 5)][..]), (&VIC, "vic20", Some("unexpanded"), &[(0x900F, 0x07, 2), (0x900E, 0xF0, 0x60)][..])] {
        let d = proj(&format!("mc-{system}"));
        let profile = match system { "c128" => "c64.char.multicolor", "vic20" => "vic20.char.multicolor", _ => "plus4.char.multicolor" };
        put(&d, "graphics/font.vcchar", &mc_charset(profile));
        if memory.is_some() { project(&d, system, memory); }
        put(&d, "a.bas", &format!("GOSUB @load_font\nFOR W=1 TO 500: NEXT W\n{}#include \"graphics/font.vcchar\" loader\n", tail(s)));
        ok(&d, "a.bas", system);
        if emu() {
            let mut v = start(&d, "a", s);
            v.cont().unwrap();
            std::thread::sleep(Duration::from_secs(2));
            for (a, mask, want) in regs { assert_eq!(byte(&mut v, *a) & mask, *want, "{system}: Register ${a:04X}"); }
            v.stop();
        }
        std::fs::remove_dir_all(&d).ok();
    }
    let d = proj("mc-m65");
    put(&d, "graphics/font.vcchar", &mc_charset("mega65.char.multicolor"));
    put(&d, "a.bas", "GOSUB @load_font\nFOR W=1 TO 5000: NEXT W\nBANK 128: POKE 263000,PEEK(53270),PEEK(53282),PEEK(53283)\nPRINT CHR$(147);\nEND\n#include \"graphics/font.vcchar\" loader\n");
    ok(&d, "a.bas", "mega65");
    if let Some(m) = xemu(&d, "a") { assert_eq!((m[263000] & 0x10, m[263001] & 15, m[263002] & 15), (0x10, 2, 5), "mega65: Multicolor nach dem Löschen des Bildschirms"); }
    std::fs::remove_dir_all(&d).ok();
}

// ---------------------------------------------------------------- Atari BASIC und Turbo BASIC XL (atari800)
// Zusätzlich `VC_ATARI_OSROM`, `VC_ATARI_BASICROM` bzw. `VC_TURBO_ATR` (eigene Dateien, nur gelesen; die Diskette wird als Kopie
// im Temp-Ordner gebootet und danach gelöscht). Messungen: `docs/data-loader-s5.md`.

fn atari_media(d: &Path) {
    put(d, "graphics/font.vcchar", &charset("font", "atari.char.antic2", 128));
    // lauter sichtbare Zeichen: Player 0 stößt damit überall auf Vordergrund
    let row = format!("[{}]", vec!["33"; 40].join(","));
    put(d, "graphics/bild.vcscreen", &format!("{{\"format\":1,\"kind\":\"screen\",\"profile\":\"atari.screen.antic2\",\"name\":\"bild\",\"colors\":{{\"fg\":12,\"bg\":148}},\"chars\":[{}]}}", vec![row; 24].join(",")));
    std::fs::copy(repo().join("testdata/beispiele/atari/pmg_ship/graphics/ship.vcpmg"), d.join("graphics/ship.vcpmg")).unwrap();
}

fn atari_project(d: &Path, dialect: &str) {
    put(d, "p.vcprj", &format!("{{\"format\":1,\"project\":{{\"name\":\"p\"}},\"targets\":[{{\"id\":\"atari8\",\"system\":\"atari8\",\"basic\":{{\"dialect\":\"{dialect}\"}}}}]}}"));
}

/// Startet `build/a.bas` und wartet auf `USR(1536)` (Haltepunkt $0600); `None` ohne die Dateien
fn atari(d: &Path, turbo: bool) -> Option<vc_emu::Atari800> {
    use vc_emu::{Atari800, RunState};
    if !emu() { return None; }
    let Ok(os) = std::env::var("VC_ATARI_OSROM") else { eprintln!("übersprungen (VC_ATARI_OSROM setzen)"); return None };
    let prg = d.join("build/a.bas");
    let mut args: Vec<String> = ["-turbo", "-nosound"].iter().map(|s| s.to_string()).collect();
    let file = if turbo {
        let Ok(atr) = std::env::var("VC_TURBO_ATR") else { eprintln!("übersprungen (VC_TURBO_ATR setzen)"); return None };
        let mut disk = vc_disk::Atr::from_bytes(&std::fs::read(atr).unwrap()).unwrap();
        if disk.dos2_is_locked("AUTORUN.BAS").is_some() { disk.dos2_remove("AUTORUN.BAS", true).unwrap(); }
        disk.dos2_add("AUTORUN.BAS", &std::fs::read(&prg).unwrap()).unwrap();
        let f = d.join("turbo.atr");
        std::fs::write(&f, disk.to_bytes()).unwrap();
        f
    } else {
        let Ok(basic) = std::env::var("VC_ATARI_BASICROM") else { eprintln!("übersprungen (VC_ATARI_BASICROM setzen)"); return None };
        args.push("-basic_rom".into());
        args.push(basic);
        prg
    };
    let mut m = Atari800::launch_with(file.to_str().unwrap(), None, Some(&os), &args).expect("atari800 starten");
    m.set_breakpoint(0x0600).unwrap();
    m.cont().unwrap();
    let end = Instant::now() + Duration::from_secs(90);
    while m.state() == RunState::Running && Instant::now() < end { std::thread::sleep(Duration::from_millis(100)); }
    if turbo { let _ = std::fs::remove_file(d.join("turbo.atr")); }
    if m.state() != RunState::Stopped { panic!("Programm nicht fertig (Abbruch mit BASIC-Fehler?)"); }
    Some(m)
}

const ATARI_END: &str = "POKE 1536,104: POKE 1537,96\nQ=USR(1536)\n@w: GOTO @w\n";

fn atari_full(tag: &str, dialect: &str) {
    use vc_emu::Backend;
    let d = proj(tag);
    atari_media(&d);
    atari_project(&d, dialect);
    let src = format!("DIM A(2)\nREAD A\nGOSUB @load_font\nGOSUB @load_bild\nGOSUB @load_ship\nREAD B\nPOKE 1540,A: POKE 1541,B\nPOKE 53278,0\nFOR J=1 TO 200: NEXT J\nPOKE 1542,PEEK(53252)\n{ATARI_END}DATA 7,8\n#include \"graphics/font.vcchar\" loader\n#include \"graphics/bild.vcscreen\" loader\n#include \"graphics/ship.vcpmg\" loader\n");
    put(&d, "a.bas", &src);
    let out = ok(&d, "a.bas", "atari8");
    let items = &out["loader"]["items"];
    let at = |i: usize, b: usize| items[i]["blocks"][b][0].as_u64().unwrap() as u16;
    let Some(mut m) = atari(&d, dialect == "turbo_basic_xl") else { std::fs::remove_dir_all(&d).ok(); return };
    let limit = out["loader"]["protect"].as_u64().unwrap();
    assert_eq!(m.read_mem(106, 1).unwrap()[0] as u64, limit / 256, "RAMTOP");
    assert_eq!(m.read_mem(0x0604, 2).unwrap(), [7, 7], "eigene DATA vor und nach dem Laden");
    let font = &bytes(&d, "font.vcchar", "atari8")[0];
    let page = m.read_mem(756, 1).unwrap()[0] as u16;
    assert_eq!(&m.read_mem(page * 256, 1024).unwrap(), font, "Zeichensatz, CHBAS={page}");
    let s = m.read_mem(88, 2).unwrap();
    assert_eq!(m.read_mem(u16::from_le_bytes([s[0], s[1]]), 960).unwrap(), bytes(&d, "bild.vcscreen", "atari8")[0], "Bildschirm");
    assert_eq!(m.read_mem(709, 2).unwrap(), [12, 148], "Farben");
    let players = bytes(&d, "ship.vcpmg", "atari8");
    for (i, p) in players.iter().enumerate() { assert_eq!(&m.read_mem(at(2, i), p.len()).unwrap(), p, "Player {i}"); }
    assert_eq!(m.read_mem(704, 4).unwrap(), [58, 134, 196, 14], "Farben der Player");
    assert_eq!(m.read_mem(559, 1).unwrap()[0], 0x3A, "DMA für Player und Missiles, eine Zeile je Byte");
    assert_ne!(m.read_mem(0x0606, 1).unwrap()[0], 0, "Player 0 ist sichtbar (Kollision mit dem Bild)");
    println!("S5 {dialect}: RAMTOP={} CHBAS={page} PMG=${:04X} P0PF={}", limit / 256, at(2, 0) - 0x400, m.read_mem(0x0606, 1).unwrap()[0]);
    m.stop();
    std::fs::remove_dir_all(&d).ok();
}

#[test]
fn atari_basic_zeichensatz_bildschirm_pmg() { atari_full("atari", "atari_basic"); }
#[test]
fn turbo_basic_zeichensatz_bildschirm_pmg() { atari_full("turbo", "turbo_basic_xl"); }

fn atari_buffer(tag: &str, dialect: &str) {
    use vc_emu::Backend;
    let d = proj(tag);
    atari_media(&d);
    atari_project(&d, dialect);
    put(&d, "a.bas", &format!("GOSUB @load_bild\nPRINT CHR$(125);\nGOSUB @show_bild\n{ATARI_END}#include \"graphics/bild.vcscreen\" loader noactivate\n"));
    ok(&d, "a.bas", "atari8");
    let Some(mut m) = atari(&d, dialect == "turbo_basic_xl") else { std::fs::remove_dir_all(&d).ok(); return };
    let s = m.read_mem(88, 2).unwrap();
    assert_eq!(m.read_mem(u16::from_le_bytes([s[0], s[1]]), 960).unwrap(), bytes(&d, "bild.vcscreen", "atari8")[0], "aus dem Puffer angezeigt");
    m.stop();
    std::fs::remove_dir_all(&d).ok();
}

#[test]
fn atari_basic_puffer_und_anzeigen() { atari_buffer("atari-puffer", "atari_basic"); }
#[test]
fn turbo_basic_puffer_und_anzeigen() { atari_buffer("turbo-puffer", "turbo_basic_xl"); }

/// Der in den Quelltext kopierte Text läuft wie der Build
#[test]
fn atari_kopierter_text_laeuft() {
    use vc_basic::loader::Options;
    use vc_emu::Backend;
    for (tag, dialect) in [("atari-kopie", "atari_basic"), ("turbo-kopie", "turbo_basic_xl")] {
        let d = proj(tag);
        atari_media(&d);
        atari_project(&d, dialect);
        let text = std::fs::read_to_string(d.join("graphics/font.vcchar")).unwrap();
        let data_dir = data();
        let medium = vc_ide::loaderdlg::Medium { root: &d, data: &data_dir, rel: "graphics/font.vcchar", text: &text };
        let copy = vc_ide::loaderdlg::copy_text(&medium, None, "", &Options::default()).unwrap();
        put(&d, "a.bas", &format!("GOSUB @load_font\n{ATARI_END}{}", copy.strip_prefix("END\n").unwrap()));
        ok(&d, "a.bas", "atari8");
        if let Some(mut m) = atari(&d, dialect == "turbo_basic_xl") {
            let page = m.read_mem(756, 1).unwrap()[0] as u16;
            assert_eq!(&m.read_mem(page * 256, 1024).unwrap(), &bytes(&d, "font.vcchar", "atari8")[0], "{dialect}");
            m.stop();
        }
        std::fs::remove_dir_all(&d).ok();
    }
}

// ---------------------------------------------------------------- Beispiele `figur/bit_basic.bas`

/// Kopie von `examples/<system>/figur` (englisch: die Spiegeldatei darüber)
fn figur(tag: &str, system: &str, english: bool) -> PathBuf {
    let d = proj(tag);
    let src = repo().join(format!("examples/{system}/figur"));
    for f in std::fs::read_dir(&src).unwrap().flatten().filter(|f| f.path().is_file()) { std::fs::copy(f.path(), d.join(f.file_name())).unwrap(); }
    for f in std::fs::read_dir(src.join("graphics")).unwrap().flatten() { std::fs::copy(f.path(), d.join("graphics").join(f.file_name())).unwrap(); }
    if english { std::fs::copy(repo().join(format!("examples/en/{system}/figur/bit_basic.bas")), d.join("bit_basic.bas")).unwrap(); }
    d
}

#[test]
fn beispiele_mit_loader_laufen() {
    use vc_emu::Backend;
    for english in [false, true] {
        for (system, target) in [("c64", "c64"), ("c128", "c128"), ("mega65", "mega65"), ("atari", "atari8")] {
            let d = figur(&format!("figur-{system}-{english}"), system, english);
            ok(&d, "bit_basic.bas", target);
            if english { std::fs::remove_dir_all(&d).ok(); continue; }
            match system {
                "c64" | "c128" if emu() => {
                    let args: Vec<String> = ["-warp", "+sound", "-minimized"].iter().map(|a| a.to_string()).collect();
                    let prg = d.join("build/bit_basic.prg");
                    let mut v = Vice::launch_with(if system == "c64" { "x64sc" } else { "x128" }, prg.to_str().unwrap(), None, &args).expect("VICE starten");
                    std::thread::sleep(Duration::from_secs(12));
                    let x = byte(&mut v, 0xD000);
                    v.cont().unwrap();
                    std::thread::sleep(Duration::from_millis(700));
                    assert_eq!(byte(&mut v, 0xD015) & 1, 1, "{system}: Bit ist zu sehen");
                    assert_ne!(byte(&mut v, 0xD000), x, "{system}: Bit wandert");
                    shot(&mut v, &format!("figur-{system}"));
                    v.stop();
                }
                "mega65" => {
                    // ohne Tastendruck läuft das Programm weiter; die Prüffassung endet nach dem ersten Schritt
                    let src = std::fs::read_to_string(d.join("bit_basic.bas")).unwrap();
                    let test = src.replace("get a$ : if a$ = \"\" then @weiter", "if x < 100 then @weiter\nbank 128 : poke 263000,peek(53269),peek(53248) : print chr$(147);");
                    assert_ne!(src, test);
                    put(&d, "t.bas", &test);
                    ok(&d, "t.bas", target);
                    if let Some(m) = xemu(&d, "t") { assert_eq!(m[263000] & 1, 1, "mega65: Bit ist zu sehen"); assert!(m[263001] > 24, "mega65: Bit wandert"); }
                }
                "atari" => {
                    let src = std::fs::read_to_string(d.join("bit_basic.bas")).unwrap();
                    let test = src.replace("IF PEEK(764)=255 THEN @weiter", "IF X<100 THEN @weiter\nPOKE 1540,PEEK(559): POKE 1536,104: POKE 1537,96\nQ=USR(1536)\n@halt: GOTO @halt");
                    assert_ne!(src, test);
                    put(&d, "a.bas", &test);
                    ok(&d, "a.bas", target);
                    if let Some(mut m) = atari(&d, false) {
                        assert_eq!(m.read_mem(0x0604, 1).unwrap()[0], 0x3A, "atari: Player sind eingeschaltet");
                        m.stop();
                    }
                }
                _ => {}
            }
            std::fs::remove_dir_all(&d).ok();
        }
    }
}

/// Kacheln (S6) auf dem Atari: Zeichensatz absolut, Bildschirm relativ zu `SAVMSC`; ohne Emulator nur Build und Plan
#[test]
fn atari_kacheln_bauen() {
    let d = proj("atari-tiles");
    for f in ["afont.vcchar", "alevel.vcscreen", "alevel_tiles.vctiles"] { std::fs::copy(repo().join(format!("testdata/beispiele/atari/gfx_demo/graphics/{f}")), d.join("graphics").join(f)).unwrap(); }
    atari_project(&d, "atari_basic");
    put(&d, "a.bas", "GOSUB @load_alevel\n@w: GOTO @w\n#include \"graphics/alevel.vcscreen\" loader\n");
    let out = ok(&d, "a.bas", "atari8");
    let it = &out["loader"]["items"][0];
    assert_eq!(it["kind"], "tiles", "{it}");
    assert_eq!(it["blocks"].as_array().unwrap().len(), 1, "nur der Zeichensatz hat eine feste Adresse: {it}");
    std::fs::remove_dir_all(&d).ok();
}

/// Songs (S7): PLAY-Lied auf dem MEGA65 – nur BASIC-Zeilen, kein DATA; der DATA-Zeiger des Programms bleibt unberührt
#[test]
fn mega65_play_lied_baut() {
    let d = proj("m65play");
    project(&d, "mega65", None);
    std::fs::copy(repo().join("testdata/beispiele/mega65/play_demo/music/tune_play.vcplay"), d.join("graphics/tune.vcplay")).unwrap();
    put(&d, "a.bas", "GOSUB @load_tune_play\nGOSUB @show_tune_play\n@w: GOTO @w\n#include \"graphics/tune.vcplay\" loader noactivate\n");
    let out = ok(&d, "a.bas", "mega65");
    let it = &out["loader"]["items"][0];
    assert_eq!(it["kind"], "play", "{it}");
    assert_eq!(it["blocks"].as_array().unwrap().len(), 0, "{it}");
    let lst = std::fs::read_dir(d.join("build")).unwrap().filter_map(|e| e.ok()).filter(|e| e.path().extension().map_or(false, |x| x == "lst" || x == "txt" || x == "bas")).map(|e| std::fs::read_to_string(e.path()).unwrap_or_default()).collect::<String>();
    assert!(!lst.to_ascii_uppercase().contains("RESTORE"), "kein RESTORE für ein Lied ohne DATA: {lst}");
    // Text zum Kopieren: Einstellungen beim Laden, Töne beim Aktivieren, nirgends DATA oder RESTORE
    let text = std::fs::read_to_string(d.join("graphics/tune.vcplay")).unwrap();
    let m = vc_ide::loaderdlg::Medium { root: &d, data: &data(), rel: "graphics/tune.vcplay", text: &text };
    let kopie = vc_ide::loaderdlg::copy_text(&m, None, "", &vc_basic::loader::Options { at: None, activate: false }).unwrap();
    let up = kopie.to_ascii_uppercase();
    assert!(up.contains("@LOAD_TUNE_PLAY:") && up.contains("@SHOW_TUNE_PLAY:") && up.contains("PLAY \""), "{kopie}");
    assert!(!up.contains("RESTORE") && !up.contains("DATA"), "{kopie}");
    assert!(up.find("ENVELOPE").unwrap() < up.find("@SHOW_TUNE_PLAY").unwrap() && up.find("@SHOW_TUNE_PLAY").unwrap() < up.find("PLAY \"").unwrap(), "{kopie}");
    std::fs::remove_dir_all(&d).ok();
}
