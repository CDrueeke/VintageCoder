// SPDX-License-Identifier: GPL-3.0-or-later
//! Scrollbibliothek `data/sys/c64/scroll.asm` auf dem Software-6502 (ohne Emulator): eine Kamerafahrt in alle Richtungen, danach muss der
//! Bildschirmspeicher (und bei `SCROLL_KACHEL` das Farb-RAM) Zelle für Zelle zur Karte passen; dazu Randanschlag, `view_prop`/`view_cell` und
//! `view_put`. Rasterzeiten und die sichtbare Darstellung prüft dieser Test nicht (dafür ist der VIC nötig).
use std::path::PathBuf;
use std::process::Command;
use vc_media::cpu6502::{Bus, Cpu};

fn wurzel() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..") }

struct Ram(Vec<u8>, Vec<u8>);             // Speicher und alle Schreibzugriffe auf $D011
impl Bus for Ram {
    // Der Strahl läuft mit: jedes Lesen von $D012 liefert die nächste Rasterzeile (die Bibliothek wartet darauf)
    fn read(&mut self, a: u16) -> u8 { let v = self.0[a as usize]; if a == 0xd012 { self.0[a as usize] = v.wrapping_add(1); } v }
    fn write(&mut self, a: u16, v: u8) { self.0[a as usize] = v; if a == 0xd011 { self.1.push(v); } }
}

const KACHELN: usize = 8;

#[derive(Clone, Copy)]
struct Fall { name: &'static str, tw: usize, th: usize, mw: usize, mh: usize, zeile: usize, hoehe: usize, spalte: usize, breite: usize, sx: bool, sy: bool, farbe: bool, puffer: Option<u16>, start: (usize, usize) }

struct Lauf { ram: Ram, cpu: Cpu, sym: std::collections::HashMap<String, u16>, karte: Vec<u8>, f: Fall }

/// Fahrt: (dx, dy, Schritte); danach folgt eine feste Zufallsfolge
fn fahrt() -> Vec<(i8, i8)> {
    let mut v = Vec::new();
    for (dx, dy, n) in [(1i8, 0i8, 20), (-1, 0, 10), (8, 0, 6), (-8, 0, 6), (0, 1, 20), (0, -1, 10), (0, 8, 6), (0, -8, 6), (1, 1, 12), (-1, -1, 8), (8, 8, 5), (-8, -8, 5), (1, -1, 8), (-1, 1, 8), (8, -8, 3), (-8, 8, 3)] {
        v.extend(std::iter::repeat((dx, dy)).take(n));
    }
    let mut z = 12345u32;
    while v.len() < 300 {
        z = z.wrapping_mul(1103515245).wrapping_add(12345);
        let d = (((z >> 16) % 17) as i8 - 8, ((z >> 8) % 17) as i8 - 8);
        v.extend(std::iter::repeat(d).take(1 + (z as usize >> 24) % 6));
    }
    v
}

fn zufallskarte(mw: usize, mh: usize) -> Vec<u8> {
    let mut z = 7u32;
    (0..mw * mh).map(|_| { z = z.wrapping_mul(69069).wrapping_add(1); ((z >> 24) as usize % KACHELN) as u8 }).collect()
}

fn bauen(f: Fall) -> Lauf {
    let dir = std::env::temp_dir().join(format!("vc-scroll-{}-{}", f.name, std::process::id()));
    let _ = std::fs::remove_dir_all(&dir); std::fs::create_dir_all(&dir).unwrap();
    let karte = zufallskarte(f.mw, f.mh);
    let liste = |v: &[u8]| v.chunks(32).map(|c| format!("        .byte {}\n", c.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(","))).collect::<String>();
    let mut q = String::from(".target c64\n.org $1000\n");
    q += &format!(".const SCROLL_X = {}\n.const SCROLL_Y = {}\n.const SCROLL_COLOR = {}\n", f.sx as u8, f.sy as u8, f.farbe as u8);
    if let Some(p) = f.puffer { q += &format!(".const SCROLL_BUFFER = ${p:04x}\n"); }
    q += "#include <c64/tiles.asm>\n#include <c64/scroll.asm>\n";
    q += &format!("start:  tiles_use c0, col, props, {}, {}, {KACHELN}, lo, hi, {}, {}\n        screen_select 0\n", f.tw, f.th, f.mw, f.mh);
    q += &format!("        view_init {}, {}, {}, {}\n        view_set {}, {}\n        brk\n", f.zeile, f.spalte, f.breite, f.hoehe, f.start.0, f.start.1);
    // ein Schritt: Marke nachstellen, verschieben, nachziehen; Carry der beiden Verschiebungen nach $02a0/$02a1
    q += "schritt: lda #58 + 8 * VIEW_ROW + 8 * 4\n        .if SCROLL_COLOR == SCROLL_FEST\n        lda #58 + 8 * VIEW_ROW + 8 * 6\n        .endif\n";
    q += "        sta $d012\n        inc vz_frame\n        jsr view_wait\n        lda $02b0\n        jsr scroll_x\n        lda #0\n        rol\n        sta $02a0\n        lda $02b1\n        jsr scroll_y\n        lda #0\n        rol\n        sta $02a1\n        jsr view_update\n        brk\n";
    q += "punkt:  lda $02b2\n        ldx $02b3\n        ldy $02b4\n        jsr view_prop\n        sta $02a2\n        stx $02a3\n        lda #0\n        rol\n        sta $02a4\n        brk\n";
    q += "setzen: lda $02b5\n        jsr view_put\n        brk\n";
    q += "aus:    jsr view_off\n        brk\n";
    q += "        tiles_runtime\n        scroll_runtime\n";
    for k in 0..f.tw * f.th { q += &format!("{}{}", if k == 0 { "c0:\n" } else { "" }, liste(&(0..KACHELN).map(|t| (t * 16 + k) as u8).collect::<Vec<_>>())); }
    q += &format!("col:\n{}props:\n{}lo:     .byte <map0\nhi:     .byte >map0\nmap0:\n{}", liste(&(1..=KACHELN as u8).collect::<Vec<_>>()), liste(&(0..KACHELN).map(|t| (t * 3) as u8).collect::<Vec<_>>()), liste(&karte));
    std::fs::write(dir.join("t.asm"), q).unwrap();
    let o = Command::new(env!("CARGO_BIN_EXE_vcc")).env("VC_TEST_ISOLATION", "1").env("VC_LANG", "de").env("VC_DATA", wurzel().join("data")).args(["asm", "t.asm", "-o", "t.prg", "--format", "prg", "--labels", "t.vs"]).current_dir(&dir).output().unwrap();
    assert!(o.status.success(), "{}: {}{}", f.name, String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
    let prg = std::fs::read(dir.join("t.prg")).unwrap();
    let sym = std::fs::read_to_string(dir.join("t.vs")).unwrap().lines().filter_map(|l| { let mut w = l.split_whitespace(); w.next()?; let a = u16::from_str_radix(w.next()?.trim_start_matches("C:"), 16).ok()?; Some((w.next()?.trim_start_matches('.').to_string(), a)) }).collect();
    let _ = std::fs::remove_dir_all(&dir);
    let mut ram = Ram(vec![0; 0x10000], Vec::new());
    let ab = u16::from_le_bytes([prg[0], prg[1]]) as usize;
    ram.0[ab..ab + prg.len() - 2].copy_from_slice(&prg[2..]);
    Lauf { ram, cpu: Cpu::new(), sym, karte, f }
}

impl Lauf {
    fn ruf(&mut self, label: &str) {
        self.cpu.pc = self.sym[label];
        for _ in 0..3_000_000 {
            if self.ram.0[self.cpu.pc as usize] == 0 { return; }
            self.cpu.step(&mut self.ram).unwrap();
        }
        panic!("{}: {label} endet nicht (pc {:04x})", self.f.name, self.cpu.pc);
    }
    fn wort(&self, label: &str) -> usize { let a = self.sym[label] as usize; self.ram.0[a] as usize | (self.ram.0[a + 1] as usize) << 8 }
    fn sichtbar(&self) -> (usize, usize) {
        let f = &self.f;
        let w = f.breite * 8 - if f.sx { 16 } else { 0 };
        let h = if !f.sy { f.hoehe * 8 } else if f.zeile == 0 { f.hoehe * 8 - 8 } else { f.hoehe * 8 - 11 };
        (w, h)
    }
    fn maxima(&self) -> (usize, usize) { let (w, h) = self.sichtbar(); (self.f.mw * self.f.tw * 8 - w, self.f.mh * self.f.th * 8 - h) }
    fn kachel(&self, spalte: usize, zeile: usize) -> (u8, usize) {
        let f = &self.f;
        let (c, r) = (spalte.min(f.mw * f.tw - 1), zeile.min(f.mh * f.th - 1));
        (self.karte[(r / f.th) * f.mw + c / f.tw], (r % f.th) * f.tw + c % f.tw)
    }
    fn vergleichen(&self, wo: &str) {
        let f = &self.f;
        let (x, y) = (self.wort("vz_x"), self.wort("vz_y"));
        let front = self.ram.0[self.sym["vz_front"] as usize];
        let basis = if front != 0 { f.puffer.unwrap() as usize } else { 0x400 };
        for r in 0..f.hoehe {
            for c in 0..f.breite {
                let (t, k) = self.kachel((x >> 3) + c, (y >> 3) + r);
                let a = (f.zeile + r) * 40 + f.spalte + c;
                assert_eq!(self.ram.0[basis + a], t * 16 + k as u8, "{} {wo}: Zeichen Zeile {r} Spalte {c} bei ({x}, {y})", f.name);
                if f.farbe { assert_eq!(self.ram.0[0xd800 + a] & 15, t + 1, "{} {wo}: Farbe Zeile {r} Spalte {c} bei ({x}, {y})", f.name); }
            }
        }
    }
    fn fahren(&mut self) {
        let (mx, my) = self.maxima();
        let (mut x, mut y) = (self.wort("vz_x"), self.wort("vz_y"));
        for (i, (dx, dy)) in fahrt().into_iter().enumerate() {
            self.ram.0[0x2b0] = dx as u8; self.ram.0[0x2b1] = dy as u8;
            self.ruf("schritt");
            let schiebe = |p: usize, d: i8, max: usize| { let n = p as i64 + d as i64; (n.clamp(0, max as i64) as usize, n < 0 || n > max as i64) };
            if self.f.sx { let (n, rand) = schiebe(x, dx, mx); x = n; assert_eq!(self.ram.0[0x2a0] == 1, rand, "{} Schritt {i}: Carry x", self.f.name); }
            if self.f.sy { let (n, rand) = schiebe(y, dy, my); y = n; assert_eq!(self.ram.0[0x2a1] == 1, rand, "{} Schritt {i}: Carry y", self.f.name); }
            assert_eq!((self.wort("vz_x"), self.wort("vz_y")), (x, y), "{} Schritt {i}: Position", self.f.name);
            self.vergleichen(&format!("Schritt {i}"));
        }
    }
}

fn start(f: Fall) -> Lauf {
    let mut l = bauen(f);
    l.ruf("start");
    let (mx, my) = l.maxima();
    let ziel = (if f.sx { f.start.0.min(mx) } else { f.start.0 & !7 }, if f.sy { f.start.1.min(my) } else { f.start.1 & !7 });
    assert_eq!((l.wort("vz_x"), l.wort("vz_y")), ziel, "{}: view_set", f.name);
    l.vergleichen("view_set");
    l
}

const GRUND: Fall = Fall { name: "", tw: 2, th: 2, mw: 100, mh: 30, zeile: 7, hoehe: 18, spalte: 0, breite: 40, sx: true, sy: true, farbe: false, puffer: None, start: (0, 0) };

#[test]
fn fahrt_in_alle_richtungen_fest_und_kachel() {
    for f in [Fall { name: "fest", ..GRUND }, Fall { name: "kachel", farbe: true, ..GRUND }, Fall { name: "ohne_kopfzeile", zeile: 0, hoehe: 25, ..GRUND }, Fall { name: "puffer", zeile: 1, hoehe: 24, puffer: Some(0x0c00), ..GRUND },
        // Farbe je Kachel mit zweitem Bildschirm: volle Höhe
        Fall { name: "kachel_puffer", zeile: 0, hoehe: 25, farbe: true, puffer: Some(0x0c00), ..GRUND }, Fall { name: "kachel_puffer_kopfzeile", zeile: 1, hoehe: 24, farbe: true, puffer: Some(0x0c00), ..GRUND }] {
        start(f).fahren();
    }
}

#[test]
fn fahrt_mit_einer_richtung_kachelmassen_und_grossen_karten() {
    for f in [
        Fall { name: "nur_x", sy: false, mh: 12, zeile: 1, hoehe: 24, farbe: true, ..GRUND },
        Fall { name: "nur_y", sx: false, mw: 20, mh: 60, farbe: true, ..GRUND },
        Fall { name: "kachel_3x3", tw: 3, th: 3, mw: 60, mh: 20, farbe: true, ..GRUND },
        Fall { name: "kachel_1x1", tw: 1, th: 1, mw: 120, mh: 60, zeile: 0, hoehe: 25, ..GRUND },
        Fall { name: "nur_y_fest", sx: false, mw: 20, mh: 60, zeile: 2, hoehe: 23, ..GRUND },
        Fall { name: "nur_x_puffer", sy: false, mh: 13, zeile: 0, hoehe: 25, farbe: true, puffer: Some(0x0c00), ..GRUND },
        Fall { name: "nur_y_puffer", sx: false, mw: 20, mh: 60, zeile: 0, hoehe: 25, farbe: true, puffer: Some(0x0c00), ..GRUND },
        // 4096 Zellen breit bzw. hoch, Start kurz vor dem Ende
        Fall { name: "breit", mw: 2048, mh: 13, sy: false, start: (32400, 0), ..GRUND },
        Fall { name: "hoch", mw: 20, mh: 2048, sx: false, farbe: true, start: (0, 32500), ..GRUND },
    ] {
        start(f).fahren();
    }
}

#[test]
fn eigenschaften_und_geaenderte_kacheln() {
    for f in [Fall { name: "eigenschaften", farbe: true, start: (403, 101), ..GRUND }, Fall { name: "eigenschaften_puffer", farbe: true, zeile: 1, hoehe: 24, puffer: Some(0x0c00), start: (403, 101), ..GRUND }] {
    let mut l = start(f);
    let (w, h) = l.sichtbar();
    for (wx, wy) in [(0usize, 0usize), (17, 9), (w - 1, h - 1), (152, 90)] {
        l.ram.0[0x2b2] = wx as u8; l.ram.0[0x2b3] = (wx >> 8) as u8; l.ram.0[0x2b4] = wy as u8;
        l.ruf("punkt");
        let (t, _) = l.kachel((l.wort("vz_x") + wx) >> 3, (l.wort("vz_y") + wy) >> 3);
        assert_eq!((l.ram.0[0x2a2], l.ram.0[0x2a3], l.ram.0[0x2a4]), (t * 3, t, 0), "Punkt ({wx}, {wy})");
        // view_put: Kachel an dieser Stelle tauschen, Karte und Bildschirm müssen folgen
        let neu = (t + 1) % KACHELN as u8;
        l.ram.0[0x2b5] = neu;
        let (spalte, zeile) = ((l.wort("vz_x") + wx) >> 3, (l.wort("vz_y") + wy) >> 3);
        l.karte[(zeile / 2) * l.f.mw + spalte / 2] = neu;
        l.ruf("setzen");
        l.vergleichen("view_put");
    }
    // nach view_put wird weiter richtig nachgezogen (vorab geholte Ränder sind verworfen)
    l.fahren();
    }
}

#[test]
fn karte_kleiner_als_das_fenster_meldet_einen_fehler() {
    let dir = std::env::temp_dir().join(format!("vc-scroll-klein-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir); std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("t.asm"), "#include <c64/tiles.asm>\n#include <c64/scroll.asm>\n.org $1000\n tiles_use c0, c0, c0, 2, 2, 8, c0, c0, 10, 12\n view_init 0, 0, 40, 25\n tiles_runtime\n scroll_runtime\nc0: .fill 64, 0\n").unwrap();
    let o = Command::new(env!("CARGO_BIN_EXE_vcc")).env("VC_TEST_ISOLATION", "1").env("VC_LANG", "de").env("VC_DATA", wurzel().join("data")).args(["asm", "t.asm", "-o", "t.prg"]).current_dir(&dir).output().unwrap();
    let t = String::from_utf8_lossy(&o.stdout).into_owned() + &String::from_utf8_lossy(&o.stderr);
    let _ = std::fs::remove_dir_all(&dir);
    assert!(!o.status.success() && t.contains("Karte kleiner als das Fenster"), "{t}");
}

#[test]
fn schmales_fenster_und_abschalten() {
    for f in [
        Fall { name: "schmal", spalte: 8, breite: 20, ..GRUND },
        Fall { name: "schmal_farbe", spalte: 15, breite: 25, zeile: 2, hoehe: 23, farbe: true, sy: false, mh: 12, ..GRUND },
    ] {
        let mut l = start(f);
        // links und rechts neben dem Fenster bleibt der Bildschirm unberührt
        l.fahren();
        for r in 0..25 { for c in (0..f.spalte).chain(f.spalte + f.breite..40) { assert_eq!(l.ram.0[0x400 + r * 40 + c], 0, "{}: Zeile {r} Spalte {c}", f.name); } }
        l.ruf("aus");
        assert_eq!((l.ram.0[0xd01a], l.ram.0[0x314], l.ram.0[0x315], l.ram.0[0xd011]), (0, 0, 0, 0x1b), "{}: view_off", f.name);
    }
}

/// Sprites an der Fensteroberkante halten den Prozessor an, die Umschaltung unter festen Zeilen kann dann erst in Rasterzeile
/// 51 + 8 * zeile ankommen. Deshalb setzt der Interrupt sofort beim Eintritt (Zeile 48 + 8 * zeile) einen Y-Wert im normalen
/// Modus, der bis dahin nirgends passt; sonst begänne dort die nächste Zeichenzeile und das Fenster verrutschte.
#[test]
fn feste_zeilen_setzen_den_y_wert_vor_der_umschaltung() {
    for (zeile, hoehe, farbe, puffer) in [(1usize, 24usize, false, None), (5, 20, false, None), (1, 24, true, Some(0x0c00))] {
        let mut l = start(Fall { name: "umschaltung", zeile, hoehe, farbe, puffer, start: (0, 40), ..GRUND });
        l.ram.0[0xea81] = 0;                       // Ende des KERNAL-Interrupts: hier hält der Testlauf an
        for fein in 0..8u8 {
            l.ram.0[0x2b0] = 0; l.ram.0[0x2b1] = if fein == 0 { 0 } else { 1 };
            l.ruf("schritt");
            let ziel = l.ram.0[l.sym["vz_r011"] as usize];
            l.ram.0[l.sym["vz_phase"] as usize] = 0;
            l.ram.0[0xd012] = (48 + 8 * zeile) as u8;
            l.ram.1.clear();
            l.ruf("vz_irq");
            let erster = l.ram.1[0];
            assert_eq!(erster & 0xf8, 0x10, "Zeile {zeile}, Ziel {ziel:02x}: erster Wert im normalen Modus, ist {erster:02x}");
            assert!(![0, 1, 2].contains(&(erster & 7)), "Zeile {zeile}, Ziel {ziel:02x}: {erster:02x} passt schon vor der Umschaltung");
            assert!(erster & 7 != 3 || ziel & 7 == 3, "Zeile {zeile}, Ziel {ziel:02x}: {erster:02x} beginnt die Zeile zu früh");
            assert_eq!(l.ram.1.last(), Some(&ziel), "Zeile {zeile}: am Ende gilt der gewollte Wert");
        }
    }
}
