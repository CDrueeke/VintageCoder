// SPDX-License-Identifier: GPL-3.0-or-later
//! Gegenprobe im Emulator: echtes DOS 2.5 und MyDOS 4.5 lesen unsere Abbilder, und wir lesen, was sie schreiben.
//!
//! Läuft nur mit `VC_ATR_ECHT=<Ordner mit DOS25.XFD, MYDOS45D.ATR, ATARIXL.ROM>` und `atari800` im Pfad (fremde Software, nicht im Repository).
//! Die Dateien dort werden nur gelesen; der Emulator bekommt Kopien in einem eigenen Ordner mit eigenem HOME und eigener Konfiguration.
//!
//! Herkunft: Treiber (`emulator/driver.asm`, `driver.hex`, `assemble.py`) und Ablauf aus Floppy Commander, `crates/retrofs/tests/atari_emulator.rs`
//! (GPL-3.0-or-later, vom Projektinhaber), auf `vc-disk` portiert.
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use vc_disk::Atr;

/// Treiber als Hexzeilen (keine Binärdatei im Quellarchiv); neu erzeugen: `assemble.py driver.asm driver.bin`, dann `xxd -p driver.bin > driver.hex`
fn driver() -> Vec<u8> {
    let hex: Vec<u8> = include_str!("emulator/driver.hex").bytes().filter(u8::is_ascii_hexdigit).collect();
    hex.chunks(2).map(|p| u8::from_str_radix(std::str::from_utf8(p).unwrap(), 16).unwrap()).collect()
}

fn quellen() -> Option<PathBuf> {
    let dir = PathBuf::from(std::env::var_os("VC_ATR_ECHT")?);
    (dir.join("DOS25.XFD").exists() && dir.join("MYDOS45D.ATR").exists() && dir.join("ATARIXL.ROM").exists()).then_some(())?;
    Command::new("atari800").arg("-v").env("HOME", std::env::temp_dir()).output().ok()?;
    Some(dir)
}

enum Step<'a> {
    /// Datei kopieren (z. B. `D2:NAME` nach `H1:F00`)
    Copy(&'a str, &'a str),
    /// Verzeichnis in eine Hostdatei schreiben
    List(&'a str, &'a str),
    /// CIO-Befehl (32 umbenennen, 33 löschen, 34 Verzeichnis anlegen)
    Xio(u8, &'a str),
    /// CIO-Befehl mit AUX1/AUX2 (254 Formatieren)
    Format(u8, u8),
}

fn table(steps: &[Step]) -> Vec<u8> {
    let mut t = Vec::new();
    let mut entry = |cmd: u8, arg: u8, a: &str, b: &[u8]| { t.extend([cmd, arg]); t.extend(a.bytes()); t.push(0x9B); t.extend(b); t.push(0x9B); };
    for s in steps {
        match s {
            Step::Copy(a, b) => entry(b'C', 0, a, b.as_bytes()),
            Step::List(a, b) => entry(b'L', 0, a, b.as_bytes()),
            Step::Xio(c, a) => entry(b'X', *c, a, b""),
            Step::Format(x, y) => entry(b'Y', 254, "D2:", &[*x, *y]),
        }
    }
    t.push(0);
    t
}

/// Bootdiskette (Kopie von DOS 2.5 oder MyDOS) mit dem Treiber als `AUTORUN.SYS`
fn boot(dir: &Path, mydos: bool, steps: &[Step]) -> Vec<u8> {
    let mut bytes = std::fs::read(dir.join(if mydos { "MYDOS45D.ATR" } else { "DOS25.XFD" })).unwrap();
    if !bytes.starts_with(&[0x96, 0x02]) {
        let para = bytes.len() / 16;
        let mut v = vec![0x96, 0x02, (para & 0xFF) as u8, (para >> 8) as u8, 128, 0, (para >> 16) as u8];
        v.resize(16, 0);
        v.extend(bytes);
        bytes = v;
    }
    let mut d = Atr::from_bytes(&bytes).unwrap();
    let mut code = driver();
    code.extend(table(steps));
    let end = 0x3000 + code.len() - 1;
    let mut xex = vec![0xFF, 0xFF, 0x00, 0x30, (end & 0xFF) as u8, (end >> 8) as u8];
    xex.extend(code);
    xex.extend([0xE0, 0x02, 0xE1, 0x02, 0x00, 0x30]);
    if d.dos2_is_locked("AUTORUN.SYS").is_some() { d.dos2_remove("AUTORUN.SYS", true).unwrap(); }
    d.dos2_add("AUTORUN.SYS", &xex).unwrap();
    d.to_bytes()
}

struct Run { host: PathBuf, log: String, d2: Vec<u8> }
impl Run {
    fn file(&self, name: &str) -> Option<Vec<u8>> {
        std::fs::read_dir(&self.host).ok()?.flatten().find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(name)).and_then(|e| std::fs::read(e.path()).ok())
    }
    fn text(&self, name: &str) -> String { String::from_utf8_lossy(&self.file(name).unwrap_or_default()).replace('\u{fffd}', "\n") }
}

fn emulator_behalten(src: &Path, tag: &str, boot: &[u8], d2: &[u8], inputs: &[(&str, &[u8])]) -> Run {
    let dir = std::env::temp_dir().join(format!("vc-atari-emu-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let host = dir.join("h");
    std::fs::create_dir_all(&host).unwrap();
    for (n, d) in inputs { std::fs::write(host.join(n), d).unwrap(); }
    std::fs::write(dir.join("boot.atr"), boot).unwrap();
    std::fs::write(dir.join("d2.atr"), d2).unwrap();
    std::fs::write(dir.join("a800.cfg"), "Atari 800 Emulator, Version 7.2.1\n").unwrap();
    let mut child = Command::new("atari800")
        .arg("-config").arg(dir.join("a800.cfg"))
        .args(["-no-autosave-config", "-xl", "-nobasic", "-nosound", "-turbo", "-nojoystick", "-xlxe_rom"]).arg(src.join("ATARIXL.ROM"))
        .args(["-hreadwrite", "-H1"]).arg(&host).arg(dir.join("boot.atr")).arg(dir.join("d2.atr"))
        .env("HOME", &dir).env("SDL_VIDEODRIVER", "dummy")
        .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null())
        .spawn().expect("atari800 starten");
    let mut run = Run { host, log: String::new(), d2: vec![] };
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(120) && run.file("DONE.TXT").is_none() { std::thread::sleep(Duration::from_millis(250)); }
    let fertig = run.file("DONE.TXT").is_some();
    // sanft beenden, damit der Emulator Änderungen an der Diskette zurückschreibt
    let _ = Command::new("kill").arg("-TERM").arg(child.id().to_string()).output();
    std::thread::sleep(Duration::from_millis(800));
    let _ = child.kill();
    let _ = child.wait();
    assert!(fertig, "{tag}: Treiber nicht beendet; Log: {:?}", run.text("LOG.TXT"));
    run.log = run.text("LOG.TXT").replace('\n', " ");
    run.d2 = std::fs::read(dir.join("d2.atr")).unwrap();
    run
}

fn probe(n: usize, seed: usize) -> Vec<u8> { (0..n).map(|i| (i * 7 + seed + i / 125) as u8).collect() }

/// Das echte DOS listet unser Abbild und kopiert die genannten Dateien heraus; Inhalt und freie Sektoren müssen stimmen
fn dos_liest(src: &Path, tag: &str, mydos: bool, d: &Atr, pfade: &[&str]) {
    let namen: Vec<(String, String)> = pfade.iter().enumerate().map(|(i, p)| (format!("D2:{}", p.replace('/', ">")), format!("H1:R{i}"))).collect();
    let mut steps = vec![Step::List("D2:*.*", "H1:DIR.TXT")];
    for (a, b) in &namen { steps.push(Step::Copy(a, b)); }
    let dir = std::env::temp_dir().join(format!("vc-atari-emu-{tag}-{}", std::process::id()));
    let run = emulator_behalten(src, tag, &boot(src, mydos, &steps), &d.to_bytes(), &[]);
    let liste = run.text("DIR.TXT");
    assert!(liste.contains(&format!("{} FREE SECTORS", d.free_sectors())) || liste.contains("999+FREE"), "{tag}: freie Sektoren laut DOS ({}): {liste}", d.free_sectors());
    for (i, p) in pfade.iter().enumerate() {
        assert_eq!(run.file(&format!("R{i}")), Some(d.dos2_read(p).unwrap()), "{tag}: {p}; Log {}", run.log);
    }
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn dos25_erweiterte_dichte_in_beide_richtungen() {
    let Some(src) = quellen() else { eprintln!("übersprungen: VC_ATR_ECHT oder atari800 fehlt"); return };
    // unsere neue Diskette, mit Dateien über Sektor 720
    let mut a = Atr::new_dos25();
    a.dos2_add("A.DAT", &probe(500, 1)).unwrap();
    a.dos2_add("BIG.DAT", &probe(95_000, 7)).unwrap();
    a.dos2_add("HOCH.DAT", &probe(3000, 3)).unwrap();
    assert!(a.dos2_check().is_empty(), "{:?}", a.dos2_check());
    dos_liest(&src, "ed-unsere", false, &a, &["A.DAT", "BIG.DAT", "HOCH.DAT"]);
    // DOS 2.5 formatiert selbst: unsere leere Diskette muss in beiden VTOC dasselbe tragen
    let leer = emulator_behalten(&src, "ed-format", &boot(&src, false, &[Step::Format(0, 0)]), &Atr::blank_with(1040, 128, false).to_bytes(), &[]);
    let (l, u) = (Atr::from_bytes(&leer.d2).unwrap(), Atr::new_dos25());
    assert_eq!(l.sector(360), u.sector(360), "VTOC 1; Log {}", leer.log);
    assert_eq!(l.sector(1024), u.sector(1024), "VTOC 2");
    // DOS schreibt auf unsere leere Diskette, wir lesen, ändern, DOS liest wieder
    let gross = probe(95_000, 9);
    let run = emulator_behalten(&src, "ed-dos-schreibt", &boot(&src, false, &[Step::Copy("H1:IN0", "D2:K.DAT"), Step::Copy("H1:IN1", "D2:G.DAT"), Step::Copy("H1:IN0", "D2:W.DAT"), Step::Xio(33, "D2:K.DAT")]),
        &u.to_bytes(), &[("IN0", &probe(900, 2)), ("IN1", &gross)]);
    let mut d = Atr::from_bytes(&run.d2).unwrap();
    assert!(d.dos2_check().is_empty(), "{:?}; Log {}", d.dos2_check(), run.log);
    assert_eq!(d.dos2_read("G.DAT").unwrap(), gross);
    assert_eq!(d.dos2_read("W.DAT").unwrap(), probe(900, 2));
    assert_eq!(&d.sector(1024)[..84], &d.sector(360)[16..100], "Spiegel wie von DOS geführt");
    d.dos2_remove("G.DAT", false).unwrap();
    d.dos2_add("NEU.DAT", &probe(100_000, 4)).unwrap();
    d.dos2_move(0, 1).unwrap();
    assert!(d.dos2_check().is_empty(), "{:?}", d.dos2_check());
    dos_liest(&src, "ed-wieder", false, &d, &["NEU.DAT", "W.DAT"]);
}

#[test]
fn mydos_in_beide_richtungen() {
    let Some(src) = quellen() else { eprintln!("übersprungen: VC_ATR_ECHT oder atari800 fehlt"); return };
    for n in [720usize, 1440, 5000] {
        let mut a = Atr::new_mydos(n).unwrap();
        a.mkdir("SUB").unwrap();
        a.mkdir("SUB/INNER").unwrap();
        a.dos2_add("A.DAT", &probe(500, 1)).unwrap();
        a.dos2_add("G.DAT", &probe((n - 200) * 200, 2)).unwrap();
        a.dos2_add("SUB/B.DAT", &probe(2000, 3)).unwrap();
        a.dos2_add("SUB/INNER/C.DAT", &probe(777, 4)).unwrap();
        a.dos2_add("Z.DAT", &probe(300, 5)).unwrap();
        // umgeordnet: Dateinummern müssen mitwandern
        a.dos2_move(3, 0).unwrap();
        a.dos2_move_in("SUB", 0, 1).unwrap();
        assert!(a.dos2_check().is_empty(), "{n}: {:?}", a.dos2_check());
        dos_liest(&src, &format!("my{n}-unsere"), true, &a, &["A.DAT", "G.DAT", "SUB/B.DAT", "SUB/INNER/C.DAT", "Z.DAT"]);
        // MyDOS schreibt auf unser Abbild, wir lesen
        let run = emulator_behalten(&src, &format!("my{n}-schreibt"), &boot(&src, true, &[Step::Xio(34, "D2:NEU"), Step::Copy("H1:IN0", "D2:NEU>M.DAT"), Step::Copy("H1:IN0", "D2:SUB>N.DAT"), Step::Xio(33, "D2:Z.DAT")]),
            &a.to_bytes(), &[("IN0", &probe(1234, 8))]);
        let d = Atr::from_bytes(&run.d2).unwrap();
        assert!(d.dos2_check().is_empty(), "{n}: {:?}; Log {}", d.dos2_check(), run.log);
        assert_eq!(d.dos2_read("NEU/M.DAT").unwrap(), probe(1234, 8), "Log {}", run.log);
        assert_eq!(d.dos2_read("SUB/N.DAT").unwrap(), probe(1234, 8));
        assert!(d.dos2_read("Z.DAT").is_err());
    }
}
