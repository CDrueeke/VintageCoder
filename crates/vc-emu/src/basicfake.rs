// SPDX-License-Identifier: GPL-3.0-or-later
//! Attrappe des C64-BASIC für Tests ohne Emulator (Sitzung und Oberfläche): legt ein Programm in den Speicher, „führt“ es anweisungsweise aus
//! (`GOTO`, `GOSUB`, `RETURN`, `END`, alles andere wirkt nicht) und hält wie der Interpreter an `$A7ED` bzw. `$A474`, wenn ein Haltepunkt zutrifft.
//! Zeiger, `CURLIN`, `TXTPTR` und der Stack liegen dort, wo sie der C64 hat.
use crate::{Backend, Bedingung, Hit, Regs, RunState};

const ANWEISUNG: u16 = 0xA7ED;
const ENDE: u16 = 0xA474;

#[derive(Debug, Clone)]
struct Zeile { nr: u16, ab: u16, tokens: Vec<u8> }

pub struct BasicFake {
    mem: Vec<u8>,
    zeilen: Vec<Zeile>,
    /// nächste Anweisung: (Zeilenindex, Versatz in den Token)
    pos: Option<(usize, usize)>,
    /// offene `GOSUB`: (Zeilenindex, Versatz hinter dem Aufruf, Zeilennummer)
    rahmen: Vec<(usize, usize, u16)>,
    stopped: bool,
    hit: Option<Hit>,
    pc: u16,
    sp: u8,
    bps: Vec<(u32, u16, Option<Bedingung>)>,
    next: u32,
    /// das Programm ist zu Ende (`READY.` wurde erreicht)
    pub ende_erreicht: bool,
}

impl BasicFake {
    /// `prg` mit Ladeadresse `$0801`; `variablen`: Bytes der einfachen Variablen (je 7), die ans Programm angehängt werden
    pub fn neu(prg: &[u8], variablen: &[u8]) -> BasicFake {
        let mut mem = vec![0u8; 0x10000];
        let body = prg.get(2..).unwrap_or(&[]);
        mem[0x0801..0x0801 + body.len()].copy_from_slice(body);
        let (mut p, mut zeilen) = (0x0801usize, vec![]);
        while mem[p] != 0 || mem[p + 1] != 0 {
            let len = mem[p + 4..].iter().position(|b| *b == 0).unwrap_or(0);
            zeilen.push(Zeile { nr: u16::from_le_bytes([mem[p + 2], mem[p + 3]]), ab: (p + 4) as u16, tokens: mem[p + 4..p + 4 + len].to_vec() });
            p += 4 + len + 1;
        }
        let vartab = p + 2;
        mem[vartab..vartab + variablen.len()].copy_from_slice(variablen);
        let ende = vartab + variablen.len();
        for (z, v) in [(0x2Bu16, 0x0801usize), (0x2D, vartab), (0x2F, ende), (0x31, ende), (0x33, 0xA000), (0x37, 0xA000)] { mem[z as usize] = v as u8; mem[z as usize + 1] = (v >> 8) as u8; }
        mem[1] = 0x37;
        mem[0x39] = 0xFF; mem[0x3A] = 0xFF;
        let pos = (!zeilen.is_empty()).then_some((0, 0));
        BasicFake { mem, zeilen, pos, rahmen: vec![], stopped: true, hit: None, pc: 0xE5CF, sp: 0xF6, bps: vec![], next: 1, ende_erreicht: false }
    }

    fn peek(&self, a: u16) -> u8 { self.mem[a as usize] }

    /// Felder (Kopf und Werte, wie im Speicher) hinter die einfachen Variablen legen
    pub fn felder(&mut self, bytes: &[u8]) {
        let zeiger = |m: &[u8], z: usize| u16::from_le_bytes([m[z], m[z + 1]]) as usize;
        let ab = zeiger(&self.mem, 0x2F);
        self.mem[ab..ab + bytes.len()].copy_from_slice(bytes);
        let ende = ab + bytes.len();
        self.mem[0x31] = ende as u8; self.mem[0x32] = (ende >> 8) as u8;
    }

    /// Versatz der Anweisung ab `off` (Leerzeichen und `:` übersprungen wie `CHRGET`; ein `:` bleibt als leere Anweisung stehen)
    fn normal(&self, zi: usize, off: usize) -> Option<(usize, usize)> {
        let t = &self.zeilen.get(zi)?.tokens;
        let mut o = off;
        while o < t.len() && t[o] == b' ' { o += 1; }
        if o >= t.len() { return (zi + 1 < self.zeilen.len()).then(|| self.normal(zi + 1, 0))?; }
        Some((zi, o))
    }

    /// Stack-Seite und Zeiger so herstellen, wie sie an der Schleife stehen
    fn darstellen(&mut self, zi: usize, off: usize) {
        let z = &self.zeilen[zi];
        let ptr = z.ab + off as u16;
        self.mem[0x39] = z.nr as u8; self.mem[0x3A] = (z.nr >> 8) as u8;
        self.mem[0x7A] = ptr as u8; self.mem[0x7B] = (ptr >> 8) as u8;
        self.mem[0x100..0x200].fill(0);
        let mut p = 0x1FFusize;
        for (zi2, off2, nr) in self.rahmen.clone() {
            let ptr2 = self.zeilen[zi2].ab + off2 as u16;
            // von oben nach unten: Rücksprung des Aufrufs, dann der Eintrag (`$8D`, Zeile, Zeiger)
            let eintrag = [0x8D, nr as u8, (nr >> 8) as u8, ptr2 as u8, (ptr2 >> 8) as u8, 0xE9, 0xA7];
            p -= 7;
            self.mem[p + 1..p + 8].copy_from_slice(&eintrag);
        }
        self.mem[p - 1] = 0xE9; self.mem[p] = 0xA7;
        self.sp = (p - 2 - 0x100) as u8;
    }

    /// Führt die Anweisung an `(zi, off)` aus und liefert die nächste
    fn ausfuehren(&mut self, zi: usize, off: usize) -> Option<(usize, usize)> {
        let t = self.zeilen[zi].tokens.clone();
        let ende = {
            let (mut quote, mut e) = (false, t.len());
            for (i, c) in t.iter().enumerate().skip(off) {
                match c { b'"' => quote = !quote, 0x8F if !quote => break, b':' if !quote => { e = i; break } _ => {} }
            }
            e
        };
        let nummer = |ab: usize| -> Option<u16> { std::str::from_utf8(&t[ab..ende]).ok().and_then(|s| s.trim().parse().ok()) };
        let weiter = |s: &BasicFake| s.normal(zi, ende + 1);
        let zeile_nr = |s: &BasicFake, n: u16| s.zeilen.iter().position(|z| z.nr == n);
        match t[off] {
            0x80 => None,
            0x89 => nummer(off + 1).and_then(|n| zeile_nr(self, n)).and_then(|i| self.normal(i, 0)),
            0x8D => {
                let nr = self.zeilen[zi].nr;
                self.rahmen.push((zi, ende, nr));
                nummer(off + 1).and_then(|n| zeile_nr(self, n)).and_then(|i| self.normal(i, 0))
            }
            0x8E => { let (zi2, off2, _) = self.rahmen.pop()?; self.normal(zi2, off2 + 1) }
            _ => weiter(self),
        }
    }

    /// Läuft, bis ein Haltepunkt zutrifft, höchstens `n` Anweisungen
    fn laufen(&mut self, n: usize) {
        for _ in 0..n {
            let Some((zi, off)) = self.pos else {
                if !self.ende_erreicht {
                    self.ende_erreicht = true;
                    if self.bps.iter().any(|(_, a, _)| *a == ENDE) { self.pc = ENDE; self.stopped = true; self.hit = Some(Hit::Exec(ENDE)); return; }
                }
                return;
            };
            self.darstellen(zi, off);
            let halt = self.bps.iter().any(|(_, a, b)| *a == ANWEISUNG && b.as_ref().map_or(true, |b| b.erfuellt(&|x| self.peek(x), self.sp)));
            if halt {
                self.pc = ANWEISUNG; self.stopped = true; self.hit = Some(Hit::Exec(ANWEISUNG)); return;
            }
            self.hit = None;
            self.pos = self.ausfuehren(zi, off);
        }
    }
}

impl Backend for BasicFake {
    fn name(&self) -> &str { "BASIC-Attrappe" }
    fn state(&mut self) -> RunState {
        if !self.stopped { self.laufen(200); }
        if self.stopped { RunState::Stopped } else { RunState::Running }
    }
    fn registers(&mut self) -> Result<Regs, String> { Ok(Regs { pc: self.pc, sp: self.sp, ..Default::default() }) }
    fn read_mem(&mut self, addr: u16, len: usize) -> Result<Vec<u8>, String> { Ok((0..len).map(|i| self.mem[(addr as usize + i) & 0xFFFF]).collect()) }
    fn write_mem(&mut self, addr: u16, data: &[u8]) -> Result<(), String> { for (i, b) in data.iter().enumerate() { self.mem[(addr as usize + i) & 0xFFFF] = *b } Ok(()) }
    fn step(&mut self) -> Result<(), String> { Ok(()) }
    fn cont(&mut self) -> Result<(), String> {
        // vom Haltepunkt aus: die Anweisung dort ausführen, sie hält nicht noch einmal
        if self.hit == Some(Hit::Exec(ANWEISUNG)) && self.stopped { if let Some((zi, off)) = self.pos { self.darstellen(zi, off); self.pos = self.ausfuehren(zi, off); } }
        self.hit = None; self.stopped = false;
        Ok(())
    }
    fn can_pause(&self) -> bool { true }
    fn pause(&mut self) -> Result<(), String> { if !self.stopped { if let Some((zi, off)) = self.pos { self.darstellen(zi, off); } self.pc = ANWEISUNG; self.hit = None; self.stopped = true; } Ok(()) }
    fn set_breakpoint(&mut self, _addr: u16) -> Result<(), String> { Ok(()) }
    fn clear_breakpoint(&mut self, _addr: u16) -> Result<(), String> { Ok(()) }
    fn breakpoints(&self) -> Vec<u16> { vec![] }
    fn set_breakpoint_if(&mut self, addr: u16, bedingung: Option<&Bedingung>) -> Result<u32, String> { let id = self.next; self.next += 1; self.bps.push((id, addr, bedingung.cloned())); Ok(id) }
    fn clear_breakpoint_id(&mut self, id: u32) -> Result<(), String> { self.bps.retain(|b| b.0 != id); Ok(()) }
    fn last_hit(&mut self) -> Option<Hit> { self.hit }
    fn komponente(&self) -> crate::Komponente { crate::Komponente::Vice }
    fn version(&self) -> Option<(u8, u8)> { Some((3, 10)) }
    fn stop(&mut self) {}
}
