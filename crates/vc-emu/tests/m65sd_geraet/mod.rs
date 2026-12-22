// SPDX-License-Identifier: GPL-3.0-or-later
//! Nachgebildeter MEGA65 für die Tests: führt die **echten Ethlet-Binärdateien** auf einem kleinen 45GS02 aus, mit Empfangs- und
//! Sendepuffer, DMA, SD-Kartenregistern (nach der Beschreibung der Hardware) und den benutzten Hypervisor-Diensten. Die SD-Karte ist ein
//! Abbild im Speicher. In Ordnern sucht der nachgebildete Hypervisor wirklich auf dem FAT32-Abbild, so wie es `src/hyppo/dos.asm`
//! beschreibt: nur 8.3-Namen, versteckte und Systemeinträge übergangen, `chdir` eine Ebene je Aufruf. Das ersetzt keinen Test am Gerät: die Nachbildung kennt nur, was wir über die Hardware zu wissen glauben.
use std::collections::{BTreeMap, VecDeque};
use std::time::Duration;
use vc_emu::m65eth::{ethlet, Strecke};

pub type Sektor = [u8; 512];

/// Karte im Speicher; nicht beschriebene Sektoren sind Nullen
#[derive(Clone, Default)]
pub struct Karte { pub sektoren: BTreeMap<u32, Sektor> }
impl Karte {
    pub fn lesen(&self, s: u32) -> Sektor { self.sektoren.get(&s).copied().unwrap_or([0; 512]) }
}

#[derive(Default)]
pub struct Stoerung {
    /// jedes n-te Paket zum Gerät bzw. jede n-te Antwort geht verloren
    pub verliere_anfrage: usize,
    pub verliere_antwort: usize,
    pub bleibt_beschaeftigt: bool,
    pub kartenfehler: bool,
    pub kein_sdhc: bool,
    /// Schreiben auf diesen Sektor speichert ein falsches Byte
    pub schreibt_falsch: Option<u32>,
}

struct Vorgang { befehl: u8, sektor: u32, raster: u32, rest: u32 }

pub struct Geraet {
    pub karte: Karte,
    pub stoerung: Stoerung,
    pub geschrieben: Vec<u32>,
    /// Abbilder, die der nachgebildete Hypervisor findet
    pub abbilder: Vec<String>,
    pub eingehaengt: Option<String>,
    /// Abbild in Laufwerk 1 (Einheit 9)
    pub eingehaengt9: Option<String>,
    /// Abbild, bei dem das Einhängen in Laufwerk 1 scheitert
    pub scheitert9: bool,
    pub sektor0_tor_geoeffnet: bool,
    pub pakete: Vec<u8>,
    antworten: VecDeque<Vec<u8>>,
    gesendet: usize,
    beantwortet: usize,
    // Maschine
    ram: Vec<u8>,
    rx: Vec<u8>,
    tx: Vec<u8>,
    sdpuffer: Sektor,
    floppypuffer: Sektor,
    sdreg: [u8; 4],
    /// Register $D689
    pub pufferwahl: u8,
    tor: bool,
    sdfehler: bool,
    vorgang: Option<Vorgang>,
    rasterlesungen: u32,
    sendelaenge: u16,
    versendet: Vec<Vec<u8>>,
    hyppo_name: String,
    hyppo_fehler: u8,
    /// Aktuelles Verzeichnis des Hypervisors: die gegangenen Ordner (leer = Stammverzeichnis)
    pub verzeichnis: Vec<String>,
    cwd: Option<u32>,
    /// zuletzt gefundener Eintrag (Name, Attribute, Anfangscluster, Länge)
    gefunden: Option<(String, u8, u32, u32)>,
    /// Ordner, in dem jeweils das eingehängte Abbild von Laufwerk 0 bzw. 1 lag
    pub eingehaengt_in: [Vec<String>; 2],
    a: u8, x: u8, y: u8, zr: u8, pc: u16, c: bool, z: bool, n: bool,
    stapel: Vec<u16>,
    datenstapel: Vec<u8>,
}

impl Geraet {
    pub fn neu(karte: Karte) -> Geraet {
        Geraet { karte, stoerung: Stoerung::default(), geschrieben: vec![], abbilder: vec![], eingehaengt: None, eingehaengt9: None, scheitert9: false, sektor0_tor_geoeffnet: false, pakete: vec![],
            antworten: VecDeque::new(), gesendet: 0, beantwortet: 0, ram: vec![0; 0x60000], rx: vec![0; 2048], tx: vec![0; 2048], sdpuffer: [0; 512],
            floppypuffer: [0xF1; 512], sdreg: [0; 4], pufferwahl: 0, tor: false, sdfehler: false, vorgang: None, rasterlesungen: 0, sendelaenge: 0, versendet: vec![],
            hyppo_name: String::new(), hyppo_fehler: 0, verzeichnis: vec![], cwd: None, gefunden: None, eingehaengt_in: Default::default(), a: 0, x: 0, y: 0, zr: 0, pc: 0, c: false, z: false, n: false, stapel: vec![], datenstapel: vec![] }
    }

    fn sektornummer(&self) -> u32 { u32::from_le_bytes(self.sdreg) }

    fn sd_zustand(&mut self) -> u8 {
        let grund = if self.stoerung.kein_sdhc { 0x00 } else { 0x10 };
        if self.stoerung.bleibt_beschaeftigt { return grund | 0x03; }
        let raster = self.rasterlesungen / 3;
        let mut beschaeftigt = 0;
        if let Some(v) = &mut self.vorgang {
            // "beschäftigt" erscheint erst, nachdem etwas Zeit vergangen ist (wie in der Hardware beschrieben)
            if raster > v.raster {
                if v.rest > 0 { v.rest -= 1; beschaeftigt = 0x03; }
                else {
                    let (befehl, s) = (v.befehl, v.sektor);
                    self.vorgang = None;
                    if self.stoerung.kartenfehler { self.sdfehler = true; }
                    else if befehl == 0x02 { self.sdpuffer = self.karte.lesen(s); }
                    else {
                        let mut d = self.sdpuffer;
                        if self.stoerung.schreibt_falsch == Some(s) { d[7] ^= 0x01; }
                        self.karte.sektoren.insert(s, d);
                        self.geschrieben.push(s);
                    }
                }
            }
        }
        grund | beschaeftigt | if self.sdfehler { 0x40 } else { 0 }
    }

    fn sd_befehl(&mut self, w: u8) {
        match w {
            0x57 => self.tor = true,
            0x4D => self.sektor0_tor_geoeffnet = true,
            0x02 | 0x03 => {
                let s = self.sektornummer();
                if self.vorgang.is_some() || (w == 0x03 && (!self.tor || s == 0)) { self.sdfehler = true; }
                else { self.sdfehler = false; self.vorgang = Some(Vorgang { befehl: w, sektor: s, raster: self.rasterlesungen / 3, rest: 3 }); }
                self.tor = false;
            }
            other => panic!("unerwarteter SD-Befehl ${other:02X}"),
        }
    }

    fn sektorpuffer(&mut self) -> &mut Sektor { if self.pufferwahl & 0x80 != 0 { &mut self.sdpuffer } else { &mut self.floppypuffer } }

    /// 28-Bit-Adresse (DMA)
    fn phys_lesen(&mut self, a: u32) -> u8 {
        match a {
            0x0FFD_E800..=0x0FFD_EFFF => self.rx[(a - 0x0FFD_E800) as usize],
            0x0FFD_6E00..=0x0FFD_6FFF => self.sektorpuffer()[(a - 0x0FFD_6E00) as usize],
            0x0FFD_36E9..=0x0FFD_36EE => [0x40, 0x47, 0x53, 1, 2, 3][(a - 0x0FFD_36E9) as usize],
            0..=0x5_FFFF => self.ram[a as usize],
            _ => panic!("DMA liest unbekannte Adresse ${a:07X}"),
        }
    }
    fn phys_schreiben(&mut self, a: u32, w: u8) {
        match a {
            0x0FFD_E800..=0x0FFD_EFFF => self.tx[(a - 0x0FFD_E800) as usize] = w,
            0x0FFD_6E00..=0x0FFD_6FFF => { let o = (a - 0x0FFD_6E00) as usize; self.sektorpuffer()[o] = w; }
            0..=0x5_FFFF => self.ram[a as usize] = w,
            _ => panic!("DMA schreibt unbekannte Adresse ${a:07X}"),
        }
    }

    fn lesen(&mut self, a: u16) -> u8 {
        match a {
            0x6800..=0x6FFF => self.rx[(a - 0x6800) as usize],
            0xD012 => { self.rasterlesungen += 1; (self.rasterlesungen / 3) as u8 }
            0xD680 => self.sd_zustand(),
            0xD689 => self.pufferwahl,
            0xD6E1 => 0x90,
            0x0000..=0x5FFF => self.ram[a as usize],
            _ => panic!("CPU liest unbekannte Adresse ${a:04X} bei ${:04X}", self.pc),
        }
    }
    fn schreiben(&mut self, a: u16, w: u8) {
        match a {
            // dieselbe Adresse: Schreiben geht in den Sendepuffer, Lesen kommt aus dem Empfangspuffer
            0x6800..=0x6FFF => self.tx[(a - 0x6800) as usize] = w,
            0xD02F => {}
            0xD680 => self.sd_befehl(w),
            0xD681..=0xD684 => self.sdreg[(a - 0xD681) as usize] = w,
            0xD689 => self.pufferwahl = w,
            0xD6E2 => self.sendelaenge = (self.sendelaenge & 0xFF00) | w as u16,
            0xD6E3 => self.sendelaenge = (self.sendelaenge & 0x00FF) | (w as u16) << 8,
            0xD6E4 => { assert_eq!(w, 1); self.versendet.push(self.tx[..self.sendelaenge as usize].to_vec()); }
            0xD707 => self.dma(),
            0xD640 => self.hyppo(),
            0x0000..=0x5FFF => self.ram[a as usize] = w,
            _ => panic!("CPU schreibt unbekannte Adresse ${a:04X} bei ${:04X}", self.pc),
        }
    }

    fn hyppo(&mut self) {
        let ok = match self.a {
            0x22 => true,
            0x04 => { self.a = 0; true }
            0x3C => { if self.x == 0 { self.cwd = None; self.verzeichnis.clear(); true } else { false } }
            0x2E => {
                let mut p = (self.y as usize) << 8;
                self.hyppo_name.clear();
                while self.ram[p] != 0 { self.hyppo_name.push(self.ram[p] as char); p += 1; }
                true
            }
            0x34 => {
                self.gefunden = self.suchen();
                if self.gefunden.is_none() { self.hyppo_fehler = 0x88; }
                self.gefunden.is_some()
            }
            0x0C => match self.gefunden.take() {
                Some((n, attr, cluster, _)) if attr & 0x10 != 0 => { self.cwd = Some(cluster); self.verzeichnis.push(n); true }
                _ => { self.hyppo_fehler = 0x87; false }
            },
            0x40 => self.einhaengen(0),
            0x46 => self.einhaengen(1),
            0x38 => { self.a = self.hyppo_fehler; true }
            s => panic!("unerwarteter Hypervisor-Dienst ${s:02X}"),
        };
        self.c = ok;
    }

    fn einhaengen(&mut self, laufwerk: usize) -> bool {
        // im Stammverzeichnis genügt die Liste `abbilder`, in einem Ordner muss die Datei auf der Karte dort liegen
        let da = if self.cwd.is_none() { self.abbilder.contains(&self.hyppo_name) } else { self.suchen().is_some_and(|e| e.1 & 0x10 == 0) };
        if !da || (laufwerk == 1 && self.scheitert9) { self.hyppo_fehler = 0x88; return false; }
        let name = Some(self.hyppo_name.clone());
        if laufwerk == 0 { self.eingehaengt = name; } else { self.eingehaengt9 = name; }
        self.eingehaengt_in[laufwerk] = self.verzeichnis.clone();
        true
    }

    /// `hyppo_name` im aktuellen Verzeichnis der Karte suchen (eigene, knappe Deutung der FAT32-Strukturen)
    fn suchen(&self) -> Option<(String, u8, u32, u32)> {
        let w16 = |s: &Sektor, o: usize| u16::from_le_bytes([s[o], s[o + 1]]) as u32;
        let w32 = |s: &Sektor, o: usize| u32::from_le_bytes([s[o], s[o + 1], s[o + 2], s[o + 3]]);
        let mbr = self.karte.lesen(0);
        let start = w32(&mbr, 0x1BE + 8);
        let bpb = self.karte.lesen(start);
        let (je_cluster, reserviert, fat_sektoren) = (bpb[13] as u32, w16(&bpb, 14), w32(&bpb, 36));
        let daten = start + reserviert + 2 * fat_sektoren;
        let mut cluster = self.cwd.unwrap_or_else(|| w32(&bpb, 44));
        while cluster >= 2 && cluster < 0x0FFF_FFF8 {
            for s in 0..je_cluster {
                let sektor = self.karte.lesen(daten + (cluster - 2) * je_cluster + s);
                for e in sektor.chunks_exact(32) {
                    // gelöscht, leer, langer Name, Datenträgername, versteckt oder System: übergangen
                    if e[0] == 0 || e[0] == 0xE5 || e[11] & 0x0F == 0x0F || e[11] & 0x0E != 0 { continue; }
                    let teil = |b: &[u8]| b.iter().map(|&c| c as char).collect::<String>().trim_end().to_string();
                    let (n, x) = (teil(&e[..8]), teil(&e[8..11]));
                    let name = if x.is_empty() { n } else { format!("{n}.{x}") };
                    if name.eq_ignore_ascii_case(&self.hyppo_name) {
                        let w = |o: usize| u16::from_le_bytes([e[o], e[o + 1]]) as u32;
                        return Some((name, e[11], w(20) << 16 | w(26), u32::from_le_bytes(e[28..32].try_into().unwrap())));
                    }
                }
            }
            cluster = w32(&self.karte.lesen(start + reserviert + cluster / 128), (cluster % 128) as usize * 4) & 0x0FFF_FFFF;
        }
        None
    }

    /// Liest die Auftragsliste hinter `STA $D707` wie der DMA-Baustein
    fn dma(&mut self) {
        let (mut quell_mb, mut ziel_mb) = (0u32, 0u32);
        loop {
            loop {
                match self.holen() {
                    0x00 => break,
                    0x80 => quell_mb = self.holen() as u32,
                    0x81 => ziel_mb = self.holen() as u32,
                    0x0B => {}
                    o => panic!("unbekannte DMA-Option ${o:02X}"),
                }
            }
            let j: Vec<u8> = (0..12).map(|_| self.holen()).collect();
            let laenge = u16::from_le_bytes([j[1], j[2]]) as u32;
            let quelle = (quell_mb << 20) | ((j[5] as u32 & 0x0F) << 16) | u16::from_le_bytes([j[3], j[4]]) as u32;
            let ziel = (ziel_mb << 20) | ((j[8] as u32 & 0x0F) << 16) | u16::from_le_bytes([j[6], j[7]]) as u32;
            for i in 0..laenge {
                let w = match j[0] & 3 { 0 => self.phys_lesen(quelle + i), 3 => quelle as u8, _ => panic!("DMA-Befehl ${:02X}", j[0]) };
                self.phys_schreiben(ziel + i, w);
            }
            if j[0] & 4 == 0 { break; }
        }
    }

    fn holen(&mut self) -> u8 { let b = self.lesen(self.pc); self.pc = self.pc.wrapping_add(1); b }
    fn wort(&mut self) -> u16 { let l = self.holen() as u16; l | (self.holen() as u16) << 8 }
    fn nz(&mut self, w: u8) -> u8 { self.z = w == 0; self.n = w & 0x80 != 0; w }
    fn adc(&mut self, w: u8) { let s = self.a as u16 + w as u16 + self.c as u16; self.c = s > 0xFF; self.a = self.nz(s as u8); }
    fn vergleich(&mut self, w: u8) { self.c = self.a >= w; let d = self.a.wrapping_sub(w); self.nz(d); }
    fn zweig(&mut self, wenn: bool) { let d = self.holen() as i8; if wenn { self.pc = self.pc.wrapping_add(d as u16); } }

    fn ausfuehren(&mut self) {
        self.pc = 0x6840;
        self.stapel.clear();
        self.zr = 0;
        for _ in 0..60_000_000u32 {
            if self.schritt() { return; }
        }
        panic!("Ethlet kehrt nicht zurück");
    }

    #[allow(dead_code)]
    /// Programm an `adresse` wie nach `SYS` beginnen; `schritt` führt dann Befehl für Befehl aus
    pub fn rufen(&mut self, adresse: u16) { self.pc = adresse; self.stapel.clear(); self.datenstapel.clear(); self.zr = 0; }

    #[allow(dead_code)]
    pub fn speicher(&mut self, adresse: u32, laenge: usize) -> &mut [u8] { &mut self.ram[adresse as usize..adresse as usize + laenge] }

    /// Ein Befehl; `true` nach dem Rücksprung zum Aufrufer
    pub fn schritt(&mut self) -> bool {
            let op = self.holen();
            match op {
                0xA9 => { let w = self.holen(); self.a = self.nz(w); }
                0xA5 => { let a = self.holen() as u16; let w = self.lesen(a); self.a = self.nz(w); }
                0xAD => { let a = self.wort(); let w = self.lesen(a); self.a = self.nz(w); }
                0xBD => { let a = self.wort().wrapping_add(self.x as u16); let w = self.lesen(a); self.a = self.nz(w); }
                0xA2 => { let w = self.holen(); self.x = self.nz(w); }
                0xA0 => { let w = self.holen(); self.y = self.nz(w); }
                0xAA => { let w = self.a; self.x = self.nz(w); }
                0x85 => { let a = self.holen() as u16; let w = self.a; self.schreiben(a, w); }
                0xB9 => { let a = self.wort().wrapping_add(self.y as u16); let w = self.lesen(a); self.a = self.nz(w); }
                0x99 => { let a = self.wort().wrapping_add(self.y as u16); let w = self.a; self.schreiben(a, w); }
                0xA6 => { let a = self.holen() as u16; let w = self.lesen(a); self.x = self.nz(w); }
                0x86 => { let a = self.holen() as u16; let w = self.x; self.schreiben(a, w); }
                0xC8 => { let w = self.y.wrapping_add(1); self.y = self.nz(w); }
                0xC0 => { let w = self.holen(); self.c = self.y >= w; let d = self.y.wrapping_sub(w); self.nz(d); }
                0x8D => { let a = self.wort(); let w = self.a; self.schreiben(a, w); }
                0x9D => { let a = self.wort().wrapping_add(self.x as u16); let w = self.a; self.schreiben(a, w); }
                0x0C => { let a = self.wort(); let w = self.lesen(a); self.z = self.a & w == 0; let n = w | self.a; self.schreiben(a, n); }
                0x29 => { let w = self.a & self.holen(); self.a = self.nz(w); }
                0x0D => { let a = self.wort(); let w = self.a | self.lesen(a); self.a = self.nz(w); }
                0x5D => { let a = self.wort().wrapping_add(self.x as u16); let w = self.a ^ self.lesen(a); self.a = self.nz(w); }
                0xC9 => { let w = self.holen(); self.vergleich(w); }
                0xCD => { let a = self.wort(); let w = self.lesen(a); self.vergleich(w); }
                0x65 => { let a = self.holen() as u16; let w = self.lesen(a); self.adc(w); }
                0xED => { let a = self.wort(); let w = self.lesen(a); self.adc(!w); }
                0x18 => self.c = false,
                0x38 => self.c = true,
                0xB8 => {}
                0xE8 => { let w = self.x.wrapping_add(1); self.x = self.nz(w); }
                0xCA => { let w = self.x.wrapping_sub(1); self.x = self.nz(w); }
                0xC6 => { let a = self.holen() as u16; let w = self.lesen(a).wrapping_sub(1); self.nz(w); self.schreiben(a, w); }
                0xF0 => { let b = self.z; self.zweig(b) }
                0xD0 => { let b = !self.z; self.zweig(b) }
                0x90 => { let b = !self.c; self.zweig(b) }
                0xB0 => { let b = self.c; self.zweig(b) }
                0x10 => { let b = !self.n; self.zweig(b) }
                0x4C => self.pc = self.wort(),
                0x20 => { let a = self.wort(); self.stapel.push(self.pc); self.pc = a; }
                0x60 => match self.stapel.pop() {
                    Some(a) => self.pc = a,
                    None => { assert_eq!(self.zr, 0, "Z muss beim Rücksprung 0 sein"); assert!(self.datenstapel.is_empty(), "Stack nicht ausgeglichen"); return true }
                },
                0x49 => { let w = self.a ^ self.holen(); self.a = self.nz(w); }
                0x25 => { let a = self.holen() as u16; let w = self.a & self.lesen(a); self.a = self.nz(w); }
                0xE6 => { let a = self.holen() as u16; let w = self.lesen(a).wrapping_add(1); self.nz(w); self.schreiben(a, w); }
                0xA3 => { let w = self.holen(); self.zr = self.nz(w); }
                0x1B => { let w = self.zr.wrapping_add(1); self.zr = self.nz(w); }
                0x3B => { let w = self.zr.wrapping_sub(1); self.zr = self.nz(w); }
                // EOM vor ($nn),z: LDA bzw. STA über den 32-Bit-Zeiger
                0xEA => {
                    let art = self.holen();
                    let p = self.holen() as usize;
                    let a = u32::from_le_bytes(self.ram[p..p + 4].try_into().unwrap()) + self.zr as u32;
                    match art {
                        0xB2 => { let w = self.phys_lesen(a); self.a = self.nz(w); }
                        0x92 => { let w = self.a; self.phys_schreiben(a, w); }
                        o => panic!("nur lda/sta [zp],z nachgebildet, nicht ${o:02X}"),
                    }
                }
                // PHP, PLP (Flags nicht nachgebildet), SEI, PHA/PLA, PHX/PLX, PHY/PLY, PHZ/PLZ
                0x08 => self.datenstapel.push(0),
                0x28 => { self.datenstapel.pop().expect("PLP"); }
                0x78 => {}
                0x48 => self.datenstapel.push(self.a),
                0x68 => { self.a = self.datenstapel.pop().expect("PLA"); }
                0xDA => self.datenstapel.push(self.x),
                0xFA => { self.x = self.datenstapel.pop().expect("PLX"); }
                0x5A => self.datenstapel.push(self.y),
                0x7A => { self.y = self.datenstapel.pop().expect("PLY"); }
                0xDB => self.datenstapel.push(self.zr),
                0xFB => { self.zr = self.datenstapel.pop().expect("PLZ"); }
                0xB5 => { let a = self.holen().wrapping_add(self.x) as u16; let w = self.lesen(a); self.a = self.nz(w); }
                0x95 => { let a = self.holen().wrapping_add(self.x) as u16; let w = self.a; self.schreiben(a, w); }
                0xEE => { let a = self.wort(); let w = self.lesen(a).wrapping_add(1); self.nz(w); self.schreiben(a, w); }
                0x1C => { let a = self.wort(); let w = self.lesen(a); self.z = self.a & w == 0; let n = w & !self.a; self.schreiben(a, n); }
                0xDD => { let a = self.wort().wrapping_add(self.x as u16); let w = self.lesen(a); self.vergleich(w); }
                0x7D => { let a = self.wort().wrapping_add(self.x as u16); let w = self.lesen(a); self.adc(w); }
                0x6D => { let a = self.wort(); let w = self.lesen(a); self.adc(w); }
                o => panic!("Opcode ${o:02X} bei ${:04X} kennt die Nachbildung nicht", self.pc.wrapping_sub(1)),
            }
            false
    }

    /// Ein Paket wie `ETHLOAD.M65` behandeln: Rahmen in den Empfangspuffer, Code ab dem Nutzteil ausführen
    pub fn empfange_rahmen(&mut self, nutzteil: &[u8]) -> Vec<Vec<u8>> {
        assert_eq!(nutzteil.len(), ethlet::NUTZTEIL);
        assert_eq!(nutzteil[0], 0xA9);
        let rahmen = rahmen(nutzteil);
        self.rx.fill(0);
        self.rx[..2].copy_from_slice(&(rahmen.len() as u16).to_le_bytes());
        self.rx[2..2 + rahmen.len()].copy_from_slice(&rahmen);
        self.tx.fill(0xEE);
        self.versendet.clear();
        self.ausfuehren();
        for a in &self.versendet {
            assert_eq!(udp_summe(a), 0xFFFF, "UDP-Prüfsumme der Antwort falsch (Ethlet {})", nutzteil[1]);
            assert_ne!(&a[60..62], &[0, 0], "Prüfsumme 0 ist unter IPv6 nicht erlaubt");
        }
        std::mem::take(&mut self.versendet)
    }
}

/// Ethernet-, IPv6- und UDP-Kopf mit erkennbaren Adressen um den Nutzteil
pub fn rahmen(nutzteil: &[u8]) -> Vec<u8> {
    let mut r = vec![0u8; 62];
    r[0..6].copy_from_slice(&[0x40, 0x47, 0x53, 1, 2, 3]);       // Ziel: MEGA65
    r[6..12].copy_from_slice(&[0xAA, 0xBB, 0xCC, 4, 5, 6]);      // Absender: PC
    r[12..14].copy_from_slice(&[0x86, 0xDD]);
    for i in 0..16 { r[22 + i] = 0x10 + i as u8; r[38 + i] = 0x50 + i as u8; }
    r[54..56].copy_from_slice(&[0x11, 0x9F]);                    // Quellport 4511
    r[56..58].copy_from_slice(&[0x11, 0x9E]);                    // Zielport 4510
    r.extend_from_slice(nutzteil);
    let udp = (8 + nutzteil.len()) as u16;
    r[14] = 0x60;
    r[18..20].copy_from_slice(&udp.to_be_bytes());
    r[20] = 17;                                                  // UDP
    r[21] = 64;
    r[58..60].copy_from_slice(&udp.to_be_bytes());
    let s = !udp_summe(&r);
    r[60..62].copy_from_slice(&(if s == 0 { 0xFFFF } else { s }).to_be_bytes());
    r
}

/// Einerkomplement-Summe wie der Empfänger sie bildet (Pseudokopf, UDP-Kopf, Nutzteil); gültig ist $FFFF
pub fn udp_summe(r: &[u8]) -> u16 {
    let laenge = u16::from_be_bytes([r[58], r[59]]) as usize;
    let mut s = 17u32 + laenge as u32;
    for w in r[22..54].chunks(2).chain(r[54..54 + laenge].chunks(2)) {
        s += u32::from(w[0]) << 8 | w.get(1).map_or(0, |&b| u32::from(b));
    }
    while s > 0xFFFF { s = (s & 0xFFFF) + (s >> 16); }
    s as u16
}

impl Strecke for Geraet {
    fn senden(&mut self, p: &[u8]) -> std::io::Result<()> {
        self.gesendet += 1;
        if self.stoerung.verliere_anfrage > 0 && self.gesendet % self.stoerung.verliere_anfrage == 0 { return Ok(()); }
        self.pakete.push(p[1]);
        // Nur die SD-, Einhänge- und Echo-Ethlets werden ausgeführt; Speicher und BASIC-Start bestätigt die Nachbildung nur
        let antworten = match p[1] {
            ethlet::KENNUNG_SCHREIBEN | ethlet::KENNUNG_BASICSTART => vec![rahmen(p)],
            _ => self.empfange_rahmen(p),
        };
        for r in antworten {
            self.beantwortet += 1;
            if self.stoerung.verliere_antwort > 0 && self.beantwortet % self.stoerung.verliere_antwort == 0 { continue; }
            self.antworten.push_back(r[62..].to_vec());
        }
        Ok(())
    }
    fn empfangen(&mut self, frist: Duration) -> std::io::Result<Option<Vec<u8>>> {
        match self.antworten.pop_front() { Some(p) => Ok(Some(p)), None => { std::thread::sleep(frist.min(Duration::from_millis(1))); Ok(None) } }
    }
}
