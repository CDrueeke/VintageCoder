// SPDX-License-Identifier: GPL-3.0-or-later
//! Messcode Spike M0: eigener, einfacher Zugang zum Binärmonitor von VICE. Er ist nötig, weil der Produktadapter keine Bedingung
//! (0x22) für beliebige Haltepunkte anbietet. Eine VICE-Instanz je `Mon`, sie wird beim Verwerfen beendet.
#![allow(dead_code)]
use std::io::{Read, Write};
use std::net::TcpStream;
use std::process::{Child, Command, Stdio};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

/// Nur eine VICE-Instanz zugleich, auch wenn die Tests nebeneinander laufen
static EINE: Mutex<()> = Mutex::new(());
pub fn sperre() -> MutexGuard<'static, ()> { EINE.lock().unwrap_or_else(|p| p.into_inner()) }

/// Lauf nur mit `VC_EMU_TESTS=1` und vorhandenem VICE 3.10
pub fn messen() -> bool {
    if std::env::var("VC_EMU_TESTS").is_err() { eprintln!("übersprungen (VC_EMU_TESTS=1 setzen)"); return false; }
    if !std::path::Path::new(VICE).is_file() { eprintln!("übersprungen ({VICE} fehlt)"); return false; }
    true
}

pub const VICE: &str = "/Applications/vice-arm64-gtk3-3.10/bin/x64sc";

pub struct Mon {
    child: Child,
    marker: String,
    s: TcpStream,
    id: u32,
    puffer: Vec<u8>,
    /// Nummer des Haltepunkts, den das letzte Ereignis als Treffer meldete
    pub treffer: Option<u32>,
    pub steht: bool,
    /// Fortsetzen-Ereignisse (0x63)
    pub fortgesetzt: u32,
}

pub struct Banks { pub ram: u16, pub rom: u16 }

impl Mon {
    pub fn start(extra: &[&str]) -> Mon {
        let port = vc_emu::free_port();
        let marker = format!("ip4://127.0.0.1:{port}");
        // eigene, leere Einstellungen: nie die Datei des Benutzers
        let heim = std::env::temp_dir().join(format!("vc-basicdbg-m0-{}", std::process::id()));
        std::fs::create_dir_all(&heim).unwrap();
        let child = Command::new(VICE).env("HOME", &heim).env("XDG_CONFIG_HOME", heim.join(".config")).env("XDG_STATE_HOME", heim.join(".state"))
            .args(["-binarymonitor", "-binarymonitoraddress", &marker, "+confirmonexit", "-sounddev", "dummy"]).args(extra)
            .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().expect("VICE starten");
        let mut s = None;
        for _ in 0..80 { if let Ok(x) = TcpStream::connect(("127.0.0.1", port)) { s = Some(x); break; } std::thread::sleep(Duration::from_millis(250)); }
        let s = s.expect("Binärmonitor nicht erreichbar");
        s.set_nodelay(false).unwrap();
        let mut m = Mon { child, marker, s, id: 0, puffer: vec![], treffer: None, steht: true, fortgesetzt: 0 };
        m.cmd(0x81, &[]).expect("Ping");
        m
    }

    /// Ein Paket lesen (Typ, Fehler, Nummer, Inhalt); `None`: nichts bis `frist`
    fn paket(&mut self, frist: Instant) -> Option<(u8, u8, u32, Vec<u8>)> {
        loop {
            if self.puffer.len() >= 12 {
                let n = u32::from_le_bytes(self.puffer[2..6].try_into().unwrap()) as usize;
                if self.puffer.len() >= 12 + n {
                    let p: Vec<u8> = self.puffer.drain(..12 + n).collect();
                    return Some((p[6], p[7], u32::from_le_bytes(p[8..12].try_into().unwrap()), p[12..].to_vec()));
                }
            }
            let rest = frist.checked_duration_since(Instant::now())?;
            self.s.set_read_timeout(Some(rest.max(Duration::from_millis(1)))).unwrap();
            let mut b = [0u8; 8192];
            match self.s.read(&mut b) { Ok(0) => panic!("VICE hat die Verbindung geschlossen"), Ok(n) => self.puffer.extend_from_slice(&b[..n]), Err(_) => return None }
        }
    }

    fn ereignis(&mut self, typ: u8, body: &[u8]) {
        match typ {
            0x62 => self.steht = true,
            0x63 => { self.steht = false; self.fortgesetzt += 1; }
            0x11 if body.len() >= 5 && body[4] == 1 => self.treffer = Some(u32::from_le_bytes(body[..4].try_into().unwrap())),
            _ => {}
        }
    }

    pub fn cmd(&mut self, code: u8, body: &[u8]) -> Result<Vec<u8>, u8> {
        self.id += 1;
        let mut m = vec![2, 2];
        m.extend((body.len() as u32).to_le_bytes());
        m.extend(self.id.to_le_bytes());
        m.push(code);
        m.extend_from_slice(body);
        self.s.write_all(&m).unwrap();
        let frist = Instant::now() + Duration::from_secs(10);
        loop {
            let (typ, err, id, b) = self.paket(frist).unwrap_or_else(|| panic!("keine Antwort auf 0x{code:02X}"));
            if id == self.id { return if err == 0 { Ok(b) } else { Err(err) }; }
            self.ereignis(typ, &b);
        }
    }

    pub fn cont(&mut self) {
        self.treffer = None;
        let vorher = self.fortgesetzt;
        let stand = self.steht;
        self.cmd(0xAA, &[]).unwrap();
        // Fortsetzen ist erst mit dem Ereignis 0x63 wahr
        let frist = Instant::now() + Duration::from_secs(2);
        while stand && self.fortgesetzt == vorher { match self.paket(frist) { Some((t, _, _, b)) => self.ereignis(t, &b), None => break } }
    }

    /// Wartet auf einen Haltepunkt-Treffer (die Maschine steht danach); `None`: keiner innerhalb von `max`
    pub fn warte(&mut self, max: Duration) -> Option<u32> {
        let frist = Instant::now() + max;
        loop {
            if self.treffer.is_some() && self.steht { return self.treffer; }
            let (t, _, _, b) = self.paket(frist)?;
            self.ereignis(t, &b);
        }
    }

    /// Laufen lassen (Treffer werden sofort fortgesetzt)
    pub fn laufen(&mut self, dauer: Duration) {
        if self.steht { self.cont(); }
        let ende = Instant::now() + dauer;
        while Instant::now() < ende { if let Some((t, _, _, b)) = self.paket(ende) { self.ereignis(t, &b); } }
    }

    pub fn banks(&mut self) -> Banks {
        let b = self.cmd(0x82, &[]).unwrap();
        let (mut p, mut ram, mut rom) = (2, 0, 0);
        for _ in 0..u16::from_le_bytes([b[0], b[1]]) {
            let n = &b[p + 4..p + 4 + b[p + 3] as usize];
            let id = u16::from_le_bytes([b[p + 1], b[p + 2]]);
            if n == b"ram" { ram = id; }
            if n == b"rom" { rom = id; }
            p += 1 + b[p] as usize;
        }
        Banks { ram, rom }
    }
    pub fn lesen_bank(&mut self, bank: u16, a: u16, n: usize) -> Vec<u8> {
        if n == 0 { return vec![]; }
        let mut body = vec![0u8];
        body.extend(a.to_le_bytes()); body.extend((a + (n - 1) as u16).to_le_bytes()); body.push(0); body.extend(bank.to_le_bytes());
        self.cmd(0x01, &body).unwrap()[2..].to_vec()
    }
    /// Sicht der CPU
    pub fn lesen(&mut self, a: u16, n: usize) -> Vec<u8> { self.lesen_bank(0, a, n) }
    pub fn schreiben(&mut self, a: u16, d: &[u8]) {
        let mut body = vec![0u8];
        body.extend(a.to_le_bytes()); body.extend((a + (d.len() - 1) as u16).to_le_bytes()); body.push(0); body.extend([0, 0]);
        body.extend_from_slice(d);
        self.cmd(0x02, &body).unwrap();
    }
    pub fn sp(&mut self) -> (u16, u8, u8) {
        let namen = self.cmd(0x83, &[0]).unwrap();
        let (mut p, mut ids) = (2, std::collections::HashMap::new());
        for _ in 0..u16::from_le_bytes([namen[0], namen[1]]) {
            ids.insert(namen[p + 1], String::from_utf8_lossy(&namen[p + 4..p + 4 + namen[p + 3] as usize]).into_owned());
            p += 1 + namen[p] as usize;
        }
        let b = self.cmd(0x31, &[0]).unwrap();
        let (mut p, mut pc, mut a, mut sp) = (2, 0, 0, 0);
        for _ in 0..u16::from_le_bytes([b[0], b[1]]) {
            let v = u16::from_le_bytes([b[p + 2], b[p + 3]]);
            match ids.get(&b[p + 1]).map(String::as_str) { Some("PC") => pc = v, Some("A") => a = v as u8, Some("SP") => sp = v as u8, _ => {} }
            p += 1 + b[p] as usize;
        }
        (pc, a, sp)
    }
    /// Ausführungs-Haltepunkt
    pub fn halt_bei(&mut self, a: u16) -> u32 {
        let mut body = a.to_le_bytes().to_vec(); body.extend(a.to_le_bytes()); body.extend([1, 1, 4, 0]);
        let b = self.cmd(0x12, &body).unwrap();
        u32::from_le_bytes(b[..4].try_into().unwrap())
    }
    pub fn loeschen(&mut self, cp: u32) { self.cmd(0x13, &cp.to_le_bytes()).unwrap(); }
    /// Bedingung setzen; `Err(code)`: der Monitor lehnt den Text ab
    pub fn bedingung(&mut self, cp: u32, text: &str) -> Result<(), u8> {
        let mut body = cp.to_le_bytes().to_vec(); body.push(text.len() as u8); body.extend_from_slice(text.as_bytes());
        self.cmd(0x22, &body).map(|_| ())
    }
    pub fn tippen(&mut self, text: &str) {
        let p = vc_emu::ascii_to_petscii(text);
        let mut body = vec![p.len() as u8]; body.extend_from_slice(&p);
        self.cmd(0x72, &body).unwrap();
    }
    /// Kalt starten lassen bis `READY.` auf dem Bildschirm steht
    pub fn hochfahren(&mut self) {
        for _ in 0..40 {
            self.laufen(Duration::from_millis(250));
            if bildschirm(&self.lesen(0x0400, 1000)).iter().any(|z| z.starts_with("READY.")) { return; }
        }
        panic!("kein READY.");
    }
    /// Programm (PRG) in den Speicher legen wie nach `LOAD`
    pub fn laden(&mut self, prg: &[u8]) {
        let (start, daten) = (u16::from_le_bytes([prg[0], prg[1]]), &prg[2..]);
        self.schreiben(start, daten);
        let ende = (start as usize + daten.len()) as u16;
        for z in [0x2D, 0x2F, 0x31] { self.schreiben(z, &ende.to_le_bytes()); }
    }
}

impl Drop for Mon {
    fn drop(&mut self) {
        // `bin/x64sc` ist ein Skript: auch den Kindprozess mit unserem Monitorport beenden (nur unseren)
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = Command::new("pkill").args(["-KILL", "-f", &self.marker]).status();
    }
}

/// Bildschirmspeicher (Screencodes, Großschrift) als Textzeilen
pub fn bildschirm(b: &[u8]) -> Vec<String> {
    b.chunks(40).map(|z| z.iter().map(|&c| match c & 0x7F { 0 => '@', x @ 1..=26 => (b'A' + x - 1) as char, x @ 32..=63 => x as char, _ => '?' }).collect::<String>().trim_end().to_string()).collect()
}

/// BASIC V2 übersetzen (Tokenizer des Projekts)
pub fn prg(quelle: &str) -> Vec<u8> {
    let data = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let d = vc_basic::Dialect::load(&data, "cbm_v2").expect("Dialekt");
    let o = vc_basic::PlainOptions::new("m0.bas", 63999);
    vc_basic::compile_plain_cbm(quelle, &d, &o, 0x0801).unwrap_or_else(|e| panic!("{e:?}")).prg
}
