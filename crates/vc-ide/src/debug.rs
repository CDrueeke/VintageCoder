// SPDX-License-Identifier: GPL-3.0-or-later
//! Debug-Sitzung der IDE: ein laufender Emulator-Adapter, Disassembler und Haltepunkte (Ausführung, Datenzugriff, Bedingung, Ignorieren).
use crate::cond::{Ctx, Expr};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};
use vc_asm::disassemble;
use vc_emu::{Backend, Hit, Komponente, Regs, RunState, WatchKind};
use vc_target::Cpu;

pub struct LaunchSpec { pub artifact: String, pub target: String, pub adapter: String, pub host: Option<String>, pub password: Option<String>, pub entry: Option<u16>, /** zusätzliche Emulator-Argumente (z. B. `-memory 8k` beim VC-20) */ pub extra_args: Vec<String> }
pub type Launcher = Box<dyn Fn(&LaunchSpec) -> Result<Box<dyn Backend>, String> + Send + Sync>;

/// Haltepunkt der Oberfläche (der Adapter kennt nur Adressen bzw. Bereiche; Bedingung und Ignorieren wertet die Sitzung aus).
#[derive(Debug, Clone)]
pub struct Point { pub id: u32, pub kind: String, pub start: u16, pub end: u16, pub cond: Option<Expr>, pub ignore: u32, pub hits: u32, watch_id: Option<u32> }

static SESSION_IDS: AtomicU64 = AtomicU64::new(1);

pub struct Session {
    pub backend: Box<dyn Backend>, pub cpu: Cpu, pub target: String, pub id: u64,
    points: Vec<Point>, next_point: u32, symbols: HashMap<String, i64>, user_stop: bool, last_stop: Option<u32>, cond_error: Option<String>, /** Adressen, an denen der BASIC-Debugger hält ([`crate::basicdbg`]): Halte dort deutet er, nicht diese Sitzung */ pub basic_orte: Vec<u16>, /** Hinweis zum letzten Schritt (Abweichung des Adapters), die Oberfläche holt ihn ab */ pub hinweis: Option<String>,
}

/// Einsprungadresse aus dem BASIC-Starter (`SYS nnnn` in der ersten Zeile eines PRG); `None`, wenn keiner vorhanden ist
pub fn sys_target(prg: &[u8]) -> Option<u16> {
    let body = prg.get(2..)?; let i = body.iter().take(12).position(|b| *b == 0x9E)?;
    let digits: String = body[i + 1..].iter().skip_while(|b| **b == b' ').take_while(|b| b.is_ascii_digit()).map(|b| *b as char).collect();
    digits.parse().ok()
}

/// Standard-Starter: VICE für `c64`, atari800 für `atari8`, die Ultimate-Hardware über `adapter = "ultimate64"`.
pub fn default_launcher() -> Launcher {
    Box::new(|s: &LaunchSpec| -> Result<Box<dyn Backend>, String> {
        if s.adapter == "ultimate64" {
            let host = s.host.as_deref().filter(|h| !h.is_empty()).ok_or("Ultimate 64: Adresse (host) fehlt")?;
            let mut u = vc_emu::Ultimate64::connect(host, s.password.as_deref())?;
            if s.target != "c64" { return Err("Die Ultimate-Hardware spielt nur C64-Programme".into()); }
            let prg = std::fs::read(&s.artifact).map_err(|e| format!("{}: {e}", s.artifact))?;
            u.run_prg(&prg)?;
            return Ok(Box::new(u));
        }
        if s.adapter == "mega65" {
            // `host`: "xemu" (startet Xemu: VC_XEMU, VC_XEMU_SD = Ordner mit MEGA65.ROM), "unix:/pfad" (laufender Xemu mit -uartmon) oder "/dev/cu.usbserial-…" (Hardware)
            let spec = s.host.as_deref().unwrap_or("xemu");
            let mut m = if spec == "xemu" || spec.is_empty() {
                let xemu = crate::settings::effective().emulator_for("mega65");
                let art = std::path::Path::new(&s.artifact); let root = crate::launch::project_root_of(art);
                let xargs = xemu.debug_args(&crate::args::ArgCtx::from_launch(&root, art, &s.target, ""))?;
                let rp = crate::roms::plan("xemu", &crate::roms::store(Some(&root), Some(&xemu)), &xargs);
                if let Some(e) = rp.error { return Err(e); }
                let rom = rp.xemu_rom.ok_or_else(|| vc_i18n::t!("rest-debug-mega65-rom").to_string())?.to_string_lossy().into_owned();
                vc_emu::Mega65::launch_xemu_rom(xemu.path.as_deref(), &rom, &xargs)?
            } else { vc_emu::Mega65::connect(spec)? };
            let prg = std::fs::read(&s.artifact).map_err(|e| format!("{}: {e}", s.artifact))?;
            let load = prg.get(0).copied().unwrap_or(1) as u16 | (prg.get(1).copied().unwrap_or(0x20) as u16) << 8;
            m.load_prg(&prg, s.entry.or_else(|| sys_target(&prg)).unwrap_or(load))?;
            return Ok(Box::new(m));
        }
        let st = crate::settings::effective();
        // Platzhalter und Katalogauswahl wie beim normalen Start; was der Debug-Start selbst setzt, fällt weg
        let art = std::path::Path::new(&s.artifact);
        let root = crate::launch::project_root_of(art);
        let ctx = crate::args::ArgCtx::from_launch(&root, art, &s.target, &crate::launch::atari_variant(&root));
        match s.target.as_str() {
            "c64" | "c128" | "plus4" | "c16" => {
                let vice = st.vice_for(&s.target);
                crate::emulators::require(&vice.kind)?;
                let user = vice.debug_args(&ctx)?;
                let mut a = crate::roms::plan(&vice.kind, &crate::roms::store(Some(&root), Some(&vice)), &user).args;
                a.extend(s.extra_args.clone()); a.extend(user);      // wie beim Starten: erst die Argumente des Projekts (C16: `-model c16`), dann die des Nutzers
                crate::emulators::launch_backend(&vice.kind, &vc_emu::Launch { kind: &vice.kind, file: Some(&s.artifact), exe: vice.path.as_deref(), args: &a, ..Default::default() })
            }
            "vic20" => {
                let vice = st.vice_for("vic20");
                crate::emulators::require(&vice.kind)?;
                let user = vice.debug_args(&ctx)?;
                let mut a = s.extra_args.clone(); a.extend(crate::roms::plan(&vice.kind, &crate::roms::store(Some(&root), Some(&vice)), &user).args); a.extend(user);
                // Steckmodul (.a0, .20, …): als Modul einlegen statt per Autostart laden
                let art = match crate::launch::vic20_cart_arg(std::path::Path::new(&s.artifact)) { Some(c) => { a.extend(c); "" } None => s.artifact.as_str() };
                crate::emulators::launch_backend(&vice.kind, &vc_emu::Launch { kind: &vice.kind, file: Some(art), exe: vice.path.as_deref(), args: &a, ..Default::default() })
            }
            "atari8" => {
                // Fujisan (TCP, mehrere Haltepunkte, Pause per Befehl) ist der Standard, wenn gefunden und das Programm ein .xex ist; sonst atari800
                let want = st.emulators.fujisan.debug_for_atari.trim().to_ascii_lowercase();
                let is_xex = s.artifact.to_ascii_lowercase().ends_with(".xex");
                let fuji = if want == "atari800" || !crate::emulators::enabled("fujisan") { None } else { crate::settings::program_path("fujisan").or_else(|| crate::launch::detect("fujisan")) };
                if let Some(exe) = fuji.filter(|_| is_xex) {
                    let port = std::env::var("VC_FUJISAN_PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(vc_emu::fujisan::DEFAULT_PORT);
                    return crate::emulators::launch_backend("fujisan", &vc_emu::Launch { kind: "fujisan", file: Some(&s.artifact), exe: Some(&exe), port, ..Default::default() });
                }
                if want == "fujisan" && crate::emulators::enabled("fujisan") { return Err(if !is_xex { "Der Fujisan-Debugger lädt nur .xex-Dateien".into() } else { format!("Fujisan nicht gefunden ({})", vc_emu::fujisan::install_hint()) }); }
                crate::emulators::require("atari800")?;
                let a8 = st.emulator_of_kind("atari8", "atari800");
                let user = a8.debug_args(&ctx)?;
                let mut a = crate::roms::plan("atari800", &crate::roms::store(Some(&root), Some(&a8)), &user).args;
                a.extend(user);
                crate::emulators::launch_backend("atari800", &vc_emu::Launch { kind: "atari800", file: Some(&s.artifact), exe: a8.path.as_deref(), args: &a, ..Default::default() })
            }
            t => Err(format!("kein Debug-Adapter für Target '{t}'")),
        }
    })
}

fn regs_json(r: &Regs) -> Value {
    json!({ "pc": r.pc, "a": r.a, "x": r.x, "y": r.y, "sp": r.sp, "flags": r.flags, "extra": r.extra.iter().map(|(n, v)| json!({ "name": n, "value": v })).collect::<Vec<_>>() })
}

/// Namen, die ein Ausdruck als Register liest
fn ist_register(name: &str) -> bool { ["a", "x", "y", "sp", "s", "pc", "p", "flags", "fn", "fv", "fb", "fd", "fi", "fz", "fc"].contains(&name) }

/// Steht der Stackpointer `a` höher als `b` (weniger auf dem Stack)? Mit Umlauf am Seitenende
fn hoeher(a: u8, b: u8) -> bool { (a.wrapping_sub(b) as i8) > 0 }

/// Hat der Einzelschritt über `op` außer dem Befehl (oder statt seiner) einen Interrupt angenommen? Dann liegen drei Byte mehr auf dem Stack, als der Befehl erklärt.
fn interrupt_angenommen(op: u8, vorher: u8, nachher: u8) -> bool {
    let befehl: i8 = match op {
        0x9A | 0x9B | 0x2B => return false,                       // setzen den Stackpointer selbst (TXS, TAS, TYS)
        0x48 | 0x08 | 0xDA | 0x5A | 0xDB => -1,
        0x68 | 0x28 | 0xFA | 0x7A | 0xFB => 1,
        0x60 => 2, 0x40 => 3,
        _ => 0,
    };
    let ist = nachher.wrapping_sub(vorher) as i8;
    ist <= -3 || befehl.wrapping_sub(ist) == 3
}

/// Auswertung ohne Register (Ultimate): nur Speicher und Symbole; `gefragt` merkt sich, dass ein Register verlangt war
struct NurSpeicher<'a> { gefragt: std::cell::Cell<bool>, backend: &'a mut dyn Backend }
impl Ctx for NurSpeicher<'_> {
    fn reg(&self, name: &str) -> Option<i64> { if ist_register(name) { self.gefragt.set(true); } None }
    fn peek(&mut self, addr: u16) -> Result<u8, String> { self.backend.read_mem(addr, 1)?.first().copied().ok_or_else(|| vc_i18n::t!("rest-debug-speicher-nicht-lesbar").to_string()) }
}

struct EvalCtx<'a> { regs: &'a Regs, backend: &'a mut dyn Backend }
impl Ctx for EvalCtx<'_> {
    fn reg(&self, name: &str) -> Option<i64> {
        let r = self.regs;
        Some(match name { "a" => r.a as i64, "x" => r.x as i64, "y" => r.y as i64, "sp" | "s" => r.sp as i64, "pc" => r.pc as i64, "p" | "flags" => r.flags as i64,
            "fn" => (r.flags >> 7 & 1) as i64, "fv" => (r.flags >> 6 & 1) as i64, "fb" => (r.flags >> 4 & 1) as i64, "fd" => (r.flags >> 3 & 1) as i64, "fi" => (r.flags >> 2 & 1) as i64, "fz" => (r.flags >> 1 & 1) as i64, "fc" => (r.flags & 1) as i64,
            other => return r.extra.iter().find(|(n, _)| n.eq_ignore_ascii_case(other)).map(|(_, v)| *v as i64) })
    }
    fn peek(&mut self, addr: u16) -> Result<u8, String> { self.backend.read_mem(addr, 1)?.first().copied().ok_or_else(|| vc_i18n::t!("rest-debug-speicher-nicht-lesbar").to_string()) }
}

impl Session {
    pub fn new(backend: Box<dyn Backend>, cpu: Cpu, target: String, symbols: HashMap<String, i64>) -> Session {
        Session { backend, cpu, target, id: SESSION_IDS.fetch_add(1, Ordering::SeqCst), points: vec![], next_point: 1, symbols, user_stop: false, last_stop: None, cond_error: None, basic_orte: vec![], hinweis: None }
    }

    pub fn points_json(&self) -> Vec<Value> {
        self.points.iter().map(|p| json!({ "id": p.id, "kind": p.kind, "start": p.start, "end": p.end, "cond": p.cond.as_ref().map(|c| c.source.clone()), "ignore": p.ignore, "hits": p.hits, "belegt": self.treffer_belegt(p) })).collect()
    }

    /// Darf die Oberfläche die Trefferzahl zeigen? Belegt ist sie nur, wo ein Halt je Durchlauf am echten Emulator nachgewiesen ist (VICE; atari800) und der Punkt dort auch
    /// sitzt: atari800 führt nur einen Ausführungs-Haltepunkt, ein verdrängter zählt nichts. Fujisan, Xemu und die MEGA65-Hardware sind dafür nicht gemessen.
    fn treffer_belegt(&self, p: &Point) -> bool {
        matches!(self.backend.komponente(), Komponente::Vice | Komponente::Atari800) && (p.kind != "exec" || self.backend.breakpoints().contains(&p.start))
    }

    pub fn state(&mut self) -> Value {
        // Bedingte Haltepunkte, die nicht zutreffen, nicht als Stopp zeigen (der Emulator kann nach dem Fortsetzen sofort wieder halten)
        for _ in 0..256 { self.tick(); if self.user_stop || self.points.is_empty() || self.basic_halt() || self.backend.state() == RunState::Running { break; } }
        let caps = self.backend.caps();
        let running = self.backend.state() == RunState::Running;
        let mut v = json!({ "active": true, "backend": self.backend.name(), "state": if running { "running" } else { "stopped" }, "canPause": self.backend.can_pause(),
                            "breakpoints": self.backend.breakpoints(), "points": self.points_json(), "stoppedAt": self.last_stop,
                            "caps": { "registers": caps.registers, "step": caps.step, "breakpoints": caps.breakpoints, "watch": caps.watch } });
        if let Some(e) = &self.cond_error { v["condError"] = json!(e); }
        if !running && caps.registers {
            match self.backend.registers() { Ok(r) => v["regs"] = regs_json(&r), Err(e) => v["error"] = json!(e) }
        }
        v
    }

    fn parse_cond(&self, cond: Option<&str>) -> Result<Option<Expr>, String> {
        match cond.map(str::trim).filter(|c| !c.is_empty()) { None => Ok(None), Some(c) => Expr::parse(c, &self.symbols).map(Some).map_err(|e| format!("Bedingung '{c}': {e}")) }
    }
    fn pause_for_edit(&mut self) -> Result<(), String> {
        if self.backend.state() == RunState::Running { self.backend.pause().map_err(|e| format!("Haltepunkte nur bei angehaltenem Emulator: {e}"))?; self.user_stop = true; }
        Ok(())
    }

    /// Ausführungs-Haltepunkt setzen/entfernen (ein Punkt je Adresse; erneutes Setzen aktualisiert Bedingung und Ignorieren).
    pub fn set_breakpoint(&mut self, addr: u16, on: bool, cond: Option<&str>, ignore: u32) -> Result<(), String> {
        // Adapter ohne Haltepunkte: die Maschine nicht anhalten, nur die Meldung des Adapters weitergeben
        if !self.backend.caps().breakpoints { return if on { self.backend.set_breakpoint(addr) } else { Ok(()) }; }
        let cond = if on { self.parse_cond(cond)? } else { None };
        self.pause_for_edit()?;
        if on {
            self.backend.set_breakpoint(addr)?;
            match self.points.iter_mut().find(|p| p.kind == "exec" && p.start == addr) {
                // geänderte Bedingung oder Ignorieren: neu zählen (wie bei den BASIC-Punkten), sonst griffe „Ignorieren“ nicht mehr
                Some(p) => { if p.ignore != ignore || p.cond.as_ref().map(|c| &c.source) != cond.as_ref().map(|c| &c.source) { p.hits = 0; } p.cond = cond; p.ignore = ignore; }
                None => { let id = self.next_point; self.next_point += 1; self.points.push(Point { id, kind: "exec".into(), start: addr, end: addr, cond, ignore, hits: 0, watch_id: None }); }
            }
        } else { self.backend.clear_breakpoint(addr)?; self.points.retain(|p| !(p.kind == "exec" && p.start == addr)); self.rearm()?; }
        Ok(())
    }

    /// Datenhaltepunkt (`read`, `write`, `access`) auf `start..=end`
    pub fn set_watch(&mut self, start: u16, end: u16, kind: &str, cond: Option<&str>, ignore: u32) -> Result<u32, String> {
        if end < start { return Err("Ende liegt vor dem Anfang".into()); }
        let wk = match kind { "read" => WatchKind::Read, "write" => WatchKind::Write, "access" => WatchKind::Access, k => return Err(format!("Art '{k}' unbekannt (read, write, access)")) };
        let cond = self.parse_cond(cond)?;
        self.pause_for_edit()?;
        let wid = self.backend.set_watch(start, end, wk)?;
        let id = self.next_point; self.next_point += 1;
        self.points.push(Point { id, kind: kind.into(), start, end, cond, ignore, hits: 0, watch_id: Some(wid) });
        Ok(id)
    }
    /// Rasterzeilen-Haltepunkt (`line`, optional ab Zyklus `cycle`); es gibt höchstens einen, ein neuer ersetzt den alten. Zeilen je Bild: [`Session::raster_lines`].
    pub fn set_raster(&mut self, line: u32, cycle: Option<u32>, cond: Option<&str>, ignore: u32) -> Result<u32, String> {
        let cond = self.parse_cond(cond)?;
        self.pause_for_edit()?;
        self.backend.set_raster_break(line, cycle)?;
        self.points.retain(|p| p.kind != "raster");
        let id = self.next_point; self.next_point += 1;
        self.points.push(Point { id, kind: "raster".into(), start: line as u16, end: cycle.map_or(u16::MAX, |c| c as u16), cond, ignore, hits: 0, watch_id: None });
        Ok(id)
    }
    /// Zeilen je Bild, wenn der Adapter einen Rasterzeilen-Haltepunkt kann
    pub fn raster_lines(&mut self) -> Option<u32> { self.backend.raster_lines() }
    /// Zyklen je Zeile (gültig sind `0..n` für „ab Zyklus“), wenn der Adapter einen Rasterzeilen-Haltepunkt kann
    pub fn raster_cycles(&mut self) -> Option<u32> { self.backend.raster_cycles() }
    pub fn clear_point(&mut self, id: u32) -> Result<(), String> {
        let p = self.points.iter().find(|p| p.id == id).cloned().ok_or("Haltepunkt unbekannt")?;
        self.pause_for_edit()?;
        if p.kind == "raster" { self.backend.clear_raster_break()?; self.points.retain(|q| q.id != id); return Ok(()); }
        match p.watch_id { Some(w) => self.backend.clear_watch(w)?, None => self.backend.clear_breakpoint(p.start)? }
        self.points.retain(|q| q.id != id); self.rearm()
    }

    /// Adapter mit nur einem Haltepunkt (MEGA65): ein weiterer verdrängt den vorigen. Nach dem Entfernen die verbliebenen erneut setzen,
    /// der zuletzt angelegte gilt. Adapter mit mehreren Haltepunkten führen sie noch, dort wird nichts gesendet.
    fn rearm(&mut self) -> Result<(), String> {
        let adressen: Vec<u16> = self.points.iter().filter(|p| p.kind == "exec").map(|p| p.start).collect();
        for a in adressen { if !self.backend.breakpoints().contains(&a) { self.backend.set_breakpoint(a)?; } }
        Ok(())
    }

    /// Wertet einen Ausdruck (Register, Symbole, `[adresse]`, Operatoren) im angehaltenen Zustand aus
    pub fn eval(&mut self, src: &str) -> Result<i64, String> {
        let e = Expr::parse(src, &self.symbols)?;
        if !self.backend.caps().registers {
            let mut c = NurSpeicher { gefragt: Default::default(), backend: &mut *self.backend };
            let r = e.eval(&mut c);
            return if c.gefragt.get() { Err(vc_i18n::t!("rest-debug-keine-register").into()) } else { r };
        }
        let regs = self.backend.registers()?;
        e.eval(&mut EvalCtx { regs: &regs, backend: &mut *self.backend })
    }

    /// Hinweis zu einem Halt, der nicht ganz dem Gewünschten entspricht (Schritt über, Haltepunkt am Rücksprung); einmal abholen
    pub fn take_hinweis(&mut self) -> Option<String> { self.hinweis.take().or_else(|| self.backend.take_hinweis()) }

    pub fn cont(&mut self) -> Result<(), String> { self.freigeben(); self.backend.cont() }
    /// Lauf beginnt (auch, wenn der BASIC-Debugger ihn angestoßen hat): der nächste Halt wird wieder geprüft
    pub fn freigeben(&mut self) { self.user_stop = false; self.last_stop = None; self.cond_error = None; }
    fn basic_halt(&mut self) -> bool { !self.basic_orte.is_empty() && matches!(self.backend.last_hit(), Some(Hit::Exec(a)) if self.basic_orte.contains(&a)) }
    pub fn pause(&mut self) -> Result<(), String> { self.user_stop = true; self.backend.pause() }

    /// Wertet nach einem Halt die Bedingungen aus und setzt den Lauf fort, wenn kein Haltepunkt „zutrifft“.
    pub fn tick(&mut self) {
        if self.user_stop || self.points.is_empty() || self.backend.state() == RunState::Running || self.basic_halt() { return; }
        let Ok(regs) = self.backend.registers() else { self.user_stop = true; return };
        let hit = self.backend.last_hit();
        let matched: Vec<usize> = self.points.iter().enumerate().filter(|(_, p)| match (hit, p.watch_id) {
            (Some(Hit::Watch(w)), Some(pw)) => w == pw,
            (Some(Hit::Raster), None) => p.kind == "raster",
            (Some(Hit::Exec(a)), None) => p.kind == "exec" && a == p.start,
            (None, None) => p.kind == "exec" && p.start == regs.pc,
            _ => false,
        }).map(|(i, _)| i).collect();
        if matched.is_empty() { self.user_stop = true; return; }          // anderer Grund (Pause, Einzelschritt, BRK …)
        // Rasterzeile: nur ein Treffer, wenn der Adapter ihn als echt meldet; sonst war es das Zeichen „Zeile verlassen“, der Lauf geht weiter
        if hit == Some(Hit::Raster) {
            match self.backend.raster_hit() { Ok(true) => {} Ok(false) => { let _ = self.backend.cont(); return; } Err(e) => { self.user_stop = true; self.cond_error = Some(e); return; } }
        }
        let mut stop = false;
        for i in matched {
            self.points[i].hits += 1;
            if self.points[i].hits <= self.points[i].ignore { continue; }
            let verdict = match self.points[i].cond.clone() {
                None => Ok(true),
                Some(c) => c.holds(&mut EvalCtx { regs: &regs, backend: &mut *self.backend }),
            };
            match verdict { Ok(true) => { stop = true; self.last_stop = Some(self.points[i].id); } Ok(false) => {} Err(e) => { stop = true; self.last_stop = Some(self.points[i].id); self.cond_error = Some(format!("Bedingung: {e}")); } }
        }
        if stop { self.user_stop = true; } else { let _ = self.backend.cont(); }
    }

    fn wait_stopped(&mut self, ms: u64) -> bool {
        let end = Instant::now() + Duration::from_millis(ms);
        while Instant::now() < end { if self.backend.state() == RunState::Stopped { return true; } std::thread::sleep(Duration::from_millis(20)); }
        false
    }

    /// `into`: Einzelschritt; `over`: JSR wird übersprungen (temporärer Haltepunkt hinter dem Aufruf).
    pub fn step(&mut self, kind: &str) -> Result<(), String> {
        if !self.backend.caps().step { return Err(vc_i18n::t!("rest-debug-kein-einzelschritt").into()); }
        if let Some(why) = self.backend.step_blocked() { return Err(why); }
        if self.backend.state() == RunState::Running { return Err(vc_i18n::t!("rest-debug-emulator-laeuft").into()); }
        self.user_stop = true; self.last_stop = None;
        if kind == "out" { return self.step_out(); }
        if kind == "over" {
            let pc = self.backend.registers()?.pc;
            if self.backend.read_mem(pc, 1)?.first() == Some(&0x20) {
                let ret = pc.wrapping_add(3);
                let temp = !self.backend.breakpoints().contains(&ret);
                // eigener Weg des Adapters (MEGA65-Hardware: Halt vor dem Befehl hinter dem `jsr`); sonst temporärer Haltepunkt
                let eigen = self.backend.step_over_jsr(pc);
                match eigen { Some(Ok(true)) => return Ok(()), Some(Err(e)) => return Err(e), _ => {} }
                if eigen.is_none() {
                    if temp { self.backend.set_breakpoint(ret)?; }
                    self.backend.cont()?;
                }
                let ok = self.wait_stopped(5000);
                if temp { if !ok { self.backend.pause().ok(); } self.backend.clear_breakpoint(ret).ok(); self.rearm()?; }
                if !ok { return Err(vc_i18n::t!("rest-debug-kein-ruecksprung-5s").into()); }
                return Ok(());
            }
        }
        self.backend.step()
    }

    /// `out` („Raus“): bis der aktuelle Unterprogramm-/Interrupt-Rücksprung (RTS/RTI) ausgeführt ist, also der Stack danach höher steht als beim Start. Ein Interrupt, der
    /// dabei eintrifft, beendet den Schritt nicht (dev#131). VICE und atari800 (Unix) laufen dafür selbst bis zum Rücksprung ([`Session::lauf_bis_ebene`]; ein Einzelschritt
    /// dauert dort einige Millisekunden, eine Warteschleife über ein Bild käme nicht rechtzeitig zurück). Sonst Einzelschritte: Aufrufe darin (JSR) werden wie bei `over` übersprungen, ein
    /// Interrupt läuft bis zu seinem `rti` durch. Nach 10 s ohne Rücksprung (Endlosschleife, Warten auf Eingabe) Abbruch mit Meldung.
    fn step_out(&mut self) -> Result<(), String> {
        let end = Instant::now() + Duration::from_secs(10);
        // eigener Weg des Adapters (MEGA65-Hardware: Rücksprungadresse aus dem Stack, lange Unterprogramme laufen dorthin, dev#87)
        match self.backend.step_out_frame() { Some(Ok(None)) => return Ok(()), Some(Ok(Some(ret))) => return self.lauf_bis_ruecksprung(ret, end), Some(Err(e)) => return Err(e), None => {} }
        let mut stand_jetzt = self.backend.registers()?;
        let start = stand_jetzt.sp;
        // Ausführungs-Haltepunkte werden übergangen wie in den Einzelschritten: für den Lauf wegnehmen und danach wieder setzen (ein Punkt in einer Warteschleife hielte sie sonst je Durchlauf an)
        if self.backend.can_step_out_run() {
            let punkte = self.backend.breakpoints();
            for a in &punkte { self.backend.clear_breakpoint(*a)?; }
            let lauf = self.backend.step_out_run().and_then(|()| self.lauf_bis_ebene(start, end));
            for a in &punkte { self.backend.set_breakpoint(*a)?; }
            return lauf;
        }
        // während eines Interrupts: Stackstand des unterbrochenen Codes; `fertig`: der Rücksprung war schon ausgeführt, als der Interrupt kam
        let (mut im_interrupt, mut fertig): (Option<u8>, bool) = (None, false);
        loop {
            let vorher = stand_jetzt;
            let op = self.backend.read_mem(vorher.pc, 1)?.first().copied().unwrap_or(0);
            if op == 0x20 { self.step("over")?; } else { self.backend.step()?; }
            stand_jetzt = self.backend.registers()?;
            let sp = stand_jetzt.sp;
            let ruecksprung = op == 0x60 || op == 0x40;
            match im_interrupt {
                Some(stand) => if op == 0x40 && !hoeher(stand, sp) { if fertig { return Ok(()); } im_interrupt = None; },
                None => if interrupt_angenommen(op, vorher.sp, sp) {
                    let stand = sp.wrapping_add(3);                                  // ohne die drei Byte des Interrupts (PC, Flags)
                    fertig = ruecksprung && hoeher(stand, vorher.sp) && hoeher(stand, start);
                    im_interrupt = Some(stand);
                } else if ruecksprung && hoeher(sp, start) { return Ok(()); },
            }
            if Instant::now() > end { return Err(vc_i18n::t!("rest-debug-kein-ruecksprung-10s").into()); }
        }
    }

    /// Der Adapter läuft bis zum Rücksprung ([`Backend::step_out_run`]). Fertig ist der Schritt erst, wenn der Stack höher steht als beim Start (`start`): andere Halte
    /// (Daten- und Rasterpunkte) und Rücksprünge aus tieferen Ebenen lassen weiterlaufen.
    fn lauf_bis_ebene(&mut self, start: u8, end: Instant) -> Result<(), String> {
        loop {
            while self.backend.state() == RunState::Running {
                if Instant::now() > end { self.backend.step_out_abort().ok(); return Err(vc_i18n::t!("rest-debug-kein-ruecksprung-10s").into()); }
                std::thread::sleep(Duration::from_millis(1));
            }
            if hoeher(self.backend.registers()?.sp, start) { return Ok(()); }
            if Instant::now() > end { return Err(vc_i18n::t!("rest-debug-kein-ruecksprung-10s").into()); }
            if self.backend.last_hit() == Some(Hit::Raster) { self.backend.raster_hit()?; }   // Rasterpunkt umschalten wie in `tick`
            self.backend.step_out_run()?;
        }
    }

    /// Der Adapter läuft zur Rücksprungadresse `ret` (Haltepunkt gesetzt): auf den Halt warten, den Hilfspunkt entfernen und die verbliebenen Haltepunkte wieder setzen
    fn lauf_bis_ruecksprung(&mut self, ret: u16, end: Instant) -> Result<(), String> {
        let ok = self.wait_stopped(end.saturating_duration_since(Instant::now()).as_millis() as u64);
        if !ok { self.backend.pause().ok(); }
        if !self.points.iter().any(|p| p.kind == "exec" && p.start == ret) { self.backend.clear_breakpoint(ret).ok(); }
        self.rearm()?;
        if ok { Ok(()) } else { Err(vc_i18n::t!("rest-debug-kein-ruecksprung-10s").into()) }
    }

    pub fn disasm(&mut self, addr: u16, count: usize) -> Result<Value, String> {
        let bytes = self.backend.read_mem(addr, (count * 3 + 3).min(0x10000 - addr as usize))?;
        let lines: Vec<Value> = disassemble(&self.cpu, &bytes, addr).into_iter().take(count)
            .map(|l| json!({ "addr": l.addr, "bytes": l.bytes, "text": l.text, "illegal": l.illegal })).collect();
        Ok(json!({ "lines": lines }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    /// Kleiner 6502 für „Schritt hinaus“: nur die Befehle der Testprogramme, ein Interrupt trifft vor dem `n`-ten Schritt ein.
    /// `statt`: der Schritt nimmt nur den Interrupt an (Befehl bleibt offen); sonst führt er erst den Befehl aus und dann den Interrupt (wie VICE, dev#131).
    #[derive(Default)]
    struct Kern { pc: u16, sp: u8, mem: Vec<u8>, schritte: u32, irq_bei: Vec<u32>, statt: bool, bp: Option<u16> }
    struct Cpu6502(Arc<Mutex<Kern>>);
    const HANDLER: u16 = 0x3000;
    impl Kern {
        fn push(&mut self, b: u8) { self.mem[0x100 + self.sp as usize] = b; self.sp = self.sp.wrapping_sub(1); }
        fn pull(&mut self) -> u8 { self.sp = self.sp.wrapping_add(1); self.mem[0x100 + self.sp as usize] }
        fn befehl(&mut self) {
            let pc = self.pc as usize;
            match self.mem[pc] {
                0x20 => { let z = u16::from_le_bytes([self.mem[pc + 1], self.mem[pc + 2]]); let r = self.pc.wrapping_add(2); self.push((r >> 8) as u8); self.push(r as u8); self.pc = z; }
                0x60 => { let lo = self.pull(); let hi = self.pull(); self.pc = u16::from_le_bytes([lo, hi]).wrapping_add(1); }
                0x40 => { self.pull(); let lo = self.pull(); let hi = self.pull(); self.pc = u16::from_le_bytes([lo, hi]); }
                0x48 => { self.push(0); self.pc += 1; }
                0x68 => { self.pull(); self.pc += 1; }
                _ => self.pc += 1,
            }
        }
        fn interrupt(&mut self) { let pc = self.pc; self.push((pc >> 8) as u8); self.push(pc as u8); self.push(0x20); self.pc = HANDLER; }
    }
    impl Backend for Cpu6502 {
        fn name(&self) -> &str { "Cpu6502" }
        fn state(&mut self) -> RunState { RunState::Stopped }
        fn registers(&mut self) -> Result<Regs, String> { let k = self.0.lock().unwrap(); Ok(Regs { pc: k.pc, sp: k.sp, ..Default::default() }) }
        fn read_mem(&mut self, a: u16, len: usize) -> Result<Vec<u8>, String> { Ok(self.0.lock().unwrap().mem[a as usize..a as usize + len].to_vec()) }
        fn write_mem(&mut self, _a: u16, _d: &[u8]) -> Result<(), String> { Ok(()) }
        fn step(&mut self) -> Result<(), String> {
            let mut k = self.0.lock().unwrap();
            k.schritte += 1;
            let irq = k.irq_bei.contains(&k.schritte);
            if irq && k.statt { k.interrupt(); } else { k.befehl(); if irq { k.interrupt(); } }
            Ok(())
        }
        /// läuft bis zum Haltepunkt (für „Schritt über“ in der Schleife)
        fn cont(&mut self) -> Result<(), String> { let mut k = self.0.lock().unwrap(); for _ in 0..1000 { k.befehl(); if Some(k.pc) == k.bp { break; } } Ok(()) }
        fn can_pause(&self) -> bool { true }
        fn pause(&mut self) -> Result<(), String> { Ok(()) }
        fn set_breakpoint(&mut self, a: u16) -> Result<(), String> { self.0.lock().unwrap().bp = Some(a); Ok(()) }
        fn clear_breakpoint(&mut self, _a: u16) -> Result<(), String> { self.0.lock().unwrap().bp = None; Ok(()) }
        fn breakpoints(&self) -> Vec<u16> { self.0.lock().unwrap().bp.iter().copied().collect() }
        fn stop(&mut self) {}
    }

    /// Unterprogramm `code` ab $1000, aufgerufen von $0800; Start bei `ab` mit Stackstand $EF - `gepusht`. Handler: `pha`, `nop`, `jsr $3100`, `pla`, `rti`
    fn hinaus(code: &[u8], ab: u16, gepusht: u8, irq_bei: &[u32], statt: bool) -> (u16, u8, u32) {
        let mut mem = vec![0xEAu8; 0x10000];
        mem[0x1000..0x1000 + code.len()].copy_from_slice(code);
        mem[0x3000..0x3007].copy_from_slice(&[0x48, 0xEA, 0x20, 0x00, 0x31, 0x68, 0x40]);
        mem[0x3100] = 0x60;
        mem[0x1F0] = 0x02; mem[0x1F1] = 0x08;          // Rücksprung nach $0803
        let k = Arc::new(Mutex::new(Kern { pc: ab, sp: 0xEF - gepusht, mem, irq_bei: irq_bei.to_vec(), statt, ..Default::default() }));
        let cpu = vc_target::load_cpu(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data")), "6510").unwrap();
        let mut s = Session::new(Box::new(Cpu6502(k.clone())), cpu, "c64".into(), Default::default());
        s.step("out").unwrap();
        let k = k.lock().unwrap();
        (k.pc, k.sp, k.schritte)
    }

    /// dev#131: Ein Interrupt während „Schritt hinaus“ darf den Lauf nicht an seinem `rti` beenden
    #[test]
    fn schritt_hinaus_endet_nicht_am_rti_eines_interrupts() {
        let code = [0xEA, 0xEA, 0xEA, 0xEA, 0x60];                                   // nop … rts
        for statt in [false, true] {
            for bei in 1..=5 {
                let (pc, sp, _) = hinaus(&code, 0x1000, 0, &[bei], statt);
                assert_eq!((pc, sp), (0x0803, 0xF1), "Interrupt bei Schritt {bei}, statt={statt}: zurück beim Aufrufer");
            }
        }
    }

    /// dev#131: auch wenn die Routine seit dem Anhalten vom Stack geholt hat (der Stand nach dem `rti` liegt dann über dem Startwert)
    #[test]
    fn schritt_hinaus_nach_pla_mit_interrupt() {
        let code = [0x48, 0xEA, 0x68, 0xEA, 0xEA, 0x60];                             // pha, nop, pla, nop, nop, rts
        for statt in [false, true] {
            for bei in 1..=5 {
                let (pc, sp, _) = hinaus(&code, 0x1001, 1, &[bei], statt);
                assert_eq!((pc, sp), (0x0803, 0xF1), "Interrupt bei Schritt {bei}, statt={statt}");
            }
        }
    }

    /// Aus einer Interruptroutine selbst führt „Schritt hinaus“ hinter ihr `rti`, auch wenn darin ein weiterer Interrupt (NMI) kommt
    #[test]
    fn schritt_hinaus_aus_interruptroutine() {
        let mem_code = [0xEA, 0xEA, 0x40];                                           // nop, nop, rti ab $1000; Stack: P, $0900
        for irq in [vec![], vec![2]] {
            let mut mem = vec![0xEAu8; 0x10000];
            mem[0x1000..0x1003].copy_from_slice(&mem_code);
            mem[0x3000] = 0x40;
            mem[0x1F0] = 0x20; mem[0x1F1] = 0x00; mem[0x1F2] = 0x09;
            let k = Arc::new(Mutex::new(Kern { pc: 0x1000, sp: 0xEF, mem, irq_bei: irq, ..Default::default() }));
            let cpu = vc_target::load_cpu(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data")), "6510").unwrap();
            let mut s = Session::new(Box::new(Cpu6502(k.clone())), cpu, "c64".into(), Default::default());
            s.step("out").unwrap();
            let k = k.lock().unwrap();
            assert_eq!((k.pc, k.sp), (0x0900, 0xF2));
        }
    }

    /// Adapter mit eigenem Lauf bis zum Rücksprung: jeder Halt liefert den nächsten Stackstand
    struct Lauf { staende: Vec<u8>, sp: u8, laeufe: Arc<Mutex<u32>> }
    impl Backend for Lauf {
        fn name(&self) -> &str { "Lauf" }
        fn state(&mut self) -> RunState { RunState::Stopped }
        fn registers(&mut self) -> Result<Regs, String> { Ok(Regs { sp: self.sp, ..Default::default() }) }
        fn read_mem(&mut self, _a: u16, len: usize) -> Result<Vec<u8>, String> { Ok(vec![0xEA; len]) }
        fn write_mem(&mut self, _a: u16, _d: &[u8]) -> Result<(), String> { Ok(()) }
        fn step(&mut self) -> Result<(), String> { panic!("keine Einzelschritte") }
        fn cont(&mut self) -> Result<(), String> { Ok(()) }
        fn can_pause(&self) -> bool { true }
        fn pause(&mut self) -> Result<(), String> { Ok(()) }
        fn set_breakpoint(&mut self, _a: u16) -> Result<(), String> { Ok(()) }
        fn clear_breakpoint(&mut self, _a: u16) -> Result<(), String> { Ok(()) }
        fn breakpoints(&self) -> Vec<u16> { vec![] }
        fn can_step_out_run(&self) -> bool { true }
        fn step_out_run(&mut self) -> Result<(), String> { *self.laeufe.lock().unwrap() += 1; self.sp = self.staende.remove(0); Ok(()) }
        fn stop(&mut self) {}
    }

    /// Halte unterhalb der Ausgangsebene (Haltepunkt in der Routine oder im Interrupt) beenden den Lauf bis zum Rücksprung nicht
    #[test]
    fn schritt_hinaus_im_lauf_wartet_auf_die_hoehere_ebene() {
        let laeufe = Arc::new(Mutex::new(0u32));
        let cpu = vc_target::load_cpu(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data")), "6510").unwrap();
        let mut s = Session::new(Box::new(Lauf { staende: vec![0xF0, 0xEA, 0xF2], sp: 0xF0, laeufe: laeufe.clone() }), cpu, "c64".into(), Default::default());
        s.step("out").unwrap();
        assert_eq!(*laeufe.lock().unwrap(), 3);
    }

    /// Adapter mit nur einem Haltepunkt, wie der MEGA65-Monitor
    struct Einer { bp: Arc<Mutex<Option<u16>>> }
    impl Backend for Einer {
        fn name(&self) -> &str { "Einer" }
        fn state(&mut self) -> RunState { RunState::Stopped }
        fn registers(&mut self) -> Result<Regs, String> { Ok(Regs { pc: 0x1800, ..Default::default() }) }
        fn read_mem(&mut self, _a: u16, len: usize) -> Result<Vec<u8>, String> { Ok(vec![0x20; len]) }
        fn write_mem(&mut self, _a: u16, _d: &[u8]) -> Result<(), String> { Ok(()) }
        fn step(&mut self) -> Result<(), String> { Ok(()) }
        fn cont(&mut self) -> Result<(), String> { Ok(()) }
        fn can_pause(&self) -> bool { true }
        fn pause(&mut self) -> Result<(), String> { Ok(()) }
        fn set_breakpoint(&mut self, a: u16) -> Result<(), String> { *self.bp.lock().unwrap() = Some(a); Ok(()) }
        fn clear_breakpoint(&mut self, a: u16) -> Result<(), String> { let mut b = self.bp.lock().unwrap(); if *b == Some(a) { *b = None; } Ok(()) }
        fn breakpoints(&self) -> Vec<u16> { self.bp.lock().unwrap().iter().copied().collect() }
        fn stop(&mut self) {}
    }

    #[test]
    fn einzelner_haltepunkt_ueberlebt_schritt_ueber_und_hilfspunkt() {
        let bp = Arc::new(Mutex::new(None));
        let cpu = vc_target::load_cpu(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data")), "45gs02").unwrap();
        let mut s = Session::new(Box::new(Einer { bp: bp.clone() }), cpu, "mega65".into(), Default::default());
        s.set_breakpoint(0x2000, true, None, 0).unwrap();
        s.step("over").unwrap();                                   // Hilfspunkt $1803
        assert_eq!(*bp.lock().unwrap(), Some(0x2000));
        s.set_breakpoint(0x3000, true, None, 0).unwrap();          // „bis hierher“
        s.set_breakpoint(0x3000, false, None, 0).unwrap();
        assert_eq!(*bp.lock().unwrap(), Some(0x2000));
    }

    /// Adapter mit eigenem „Schritt hinaus“ (Rücksprungadresse $1900), nur ein Haltepunkt
    struct Hinaus { bp: Arc<Mutex<Option<u16>>>, schritte: Arc<Mutex<u32>> }
    impl Backend for Hinaus {
        fn name(&self) -> &str { "Hinaus" }
        fn state(&mut self) -> RunState { RunState::Stopped }
        fn registers(&mut self) -> Result<Regs, String> { Ok(Regs { pc: 0x1800, ..Default::default() }) }
        fn read_mem(&mut self, _a: u16, len: usize) -> Result<Vec<u8>, String> { Ok(vec![0xEA; len]) }
        fn write_mem(&mut self, _a: u16, _d: &[u8]) -> Result<(), String> { Ok(()) }
        fn step(&mut self) -> Result<(), String> { *self.schritte.lock().unwrap() += 1; Ok(()) }
        fn cont(&mut self) -> Result<(), String> { Ok(()) }
        fn can_pause(&self) -> bool { true }
        fn pause(&mut self) -> Result<(), String> { Ok(()) }
        fn set_breakpoint(&mut self, a: u16) -> Result<(), String> { *self.bp.lock().unwrap() = Some(a); Ok(()) }
        fn clear_breakpoint(&mut self, a: u16) -> Result<(), String> { let mut b = self.bp.lock().unwrap(); if *b == Some(a) { *b = None; } Ok(()) }
        fn breakpoints(&self) -> Vec<u16> { self.bp.lock().unwrap().iter().copied().collect() }
        fn step_out_frame(&mut self) -> Option<Result<Option<u16>, String>> { *self.bp.lock().unwrap() = Some(0x1900); Some(Ok(Some(0x1900))) }
        fn stop(&mut self) {}
    }

    #[test]
    fn schritt_hinaus_ueber_adapter_setzt_den_haltepunkt_des_nutzers_wieder() {
        let (bp, schritte) = (Arc::new(Mutex::new(None)), Arc::new(Mutex::new(0u32)));
        let cpu = vc_target::load_cpu(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data")), "45gs02").unwrap();
        let mut s = Session::new(Box::new(Hinaus { bp: bp.clone(), schritte: schritte.clone() }), cpu, "mega65".into(), Default::default());
        s.set_breakpoint(0x2000, true, None, 0).unwrap();
        s.step("out").unwrap();
        assert_eq!(*bp.lock().unwrap(), Some(0x2000));
        s.set_breakpoint(0x1900, true, None, 0).unwrap();          // eigener Haltepunkt genau am Rücksprung: bleibt
        s.step("out").unwrap();
        assert_eq!(*bp.lock().unwrap(), Some(0x1900));
        assert_eq!(*schritte.lock().unwrap(), 0);
    }

    /// Adapter mit Rasterzeilen-Haltepunkt: meldet jeden Halt als Rasterhalt, `raster_hit` wechselt wie VICE zwischen „Treffer“ und „Zeile verlassen“
    struct Rast { scharf: Arc<Mutex<bool>>, conts: Arc<Mutex<u32>>, gesetzt: Arc<Mutex<Option<(u32, Option<u32>)>>> }
    impl Backend for Rast {
        fn name(&self) -> &str { "Rast" }
        fn komponente(&self) -> Komponente { Komponente::Vice }
        fn state(&mut self) -> RunState { RunState::Stopped }
        fn registers(&mut self) -> Result<Regs, String> { Ok(Regs { pc: 0x0900, ..Default::default() }) }
        fn read_mem(&mut self, _a: u16, len: usize) -> Result<Vec<u8>, String> { Ok(vec![0xEA; len]) }
        fn write_mem(&mut self, _a: u16, _d: &[u8]) -> Result<(), String> { Ok(()) }
        fn step(&mut self) -> Result<(), String> { Ok(()) }
        fn cont(&mut self) -> Result<(), String> { *self.conts.lock().unwrap() += 1; Ok(()) }
        fn can_pause(&self) -> bool { true }
        fn pause(&mut self) -> Result<(), String> { Ok(()) }
        fn set_breakpoint(&mut self, _a: u16) -> Result<(), String> { Ok(()) }
        fn clear_breakpoint(&mut self, _a: u16) -> Result<(), String> { Ok(()) }
        fn breakpoints(&self) -> Vec<u16> { vec![] }
        fn raster_lines(&mut self) -> Option<u32> { Some(312) }
        fn raster_cycles(&mut self) -> Option<u32> { Some(63) }
        fn set_raster_break(&mut self, l: u32, c: Option<u32>) -> Result<(), String> { *self.gesetzt.lock().unwrap() = Some((l, c)); *self.scharf.lock().unwrap() = true; Ok(()) }
        fn clear_raster_break(&mut self) -> Result<(), String> { *self.gesetzt.lock().unwrap() = None; Ok(()) }
        fn last_hit(&mut self) -> Option<Hit> { Some(Hit::Raster) }
        fn raster_hit(&mut self) -> Result<bool, String> { let mut s = self.scharf.lock().unwrap(); let echt = *s; *s = !*s; Ok(echt) }
        fn stop(&mut self) {}
    }

    #[test]
    fn rasterpunkt_haelt_nur_bei_echtem_treffer_und_laeuft_beim_verlassen_der_zeile_weiter() {
        let (scharf, conts, gesetzt) = (Arc::new(Mutex::new(true)), Arc::new(Mutex::new(0u32)), Arc::new(Mutex::new(None)));
        let cpu = vc_target::load_cpu(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data")), "6510").unwrap();
        let mut s = Session::new(Box::new(Rast { scharf: scharf.clone(), conts: conts.clone(), gesetzt: gesetzt.clone() }), cpu, "c64".into(), Default::default());
        assert_eq!(s.raster_lines(), Some(312));
        let id = s.set_raster(100, Some(20), None, 0).unwrap();
        assert_eq!(*gesetzt.lock().unwrap(), Some((100, Some(20))));
        let p = &s.points_json()[0]; assert_eq!((p["kind"].as_str(), p["start"].as_u64(), p["end"].as_u64()), (Some("raster"), Some(100), Some(20)));
        s.tick();                                                    // echter Treffer: bleibt stehen, kein Fortsetzen
        assert_eq!(*conts.lock().unwrap(), 0);
        assert_eq!(s.state()["stoppedAt"], id);
        assert_eq!(s.points_json()[0]["hits"], 1);
        // nach `cont` (Benutzer) meldet der Adapter erst „Zeile verlassen“: die Sitzung setzt selbst fort und zählt keinen Treffer
        s.cont().unwrap(); *conts.lock().unwrap() = 0;
        s.tick();
        assert_eq!(*conts.lock().unwrap(), 1, "Zeichen „Zeile verlassen“: die Sitzung setzt den Lauf fort");
        assert_eq!(s.points_json()[0]["hits"], 1);
        // ein zweiter Rasterpunkt ersetzt den ersten; löschen ruft den Adapter
        s.set_raster(50, None, None, 0).unwrap();
        assert_eq!(s.points_json().len(), 1); assert_eq!(*gesetzt.lock().unwrap(), Some((50, None)));
        let id2 = s.points_json()[0]["id"].as_u64().unwrap() as u32; s.clear_point(id2).unwrap();
        assert!(s.points_json().is_empty() && gesetzt.lock().unwrap().is_none());
    }

    /// Adapter mit nur einem Haltepunkt und wählbarer Komponente; jeder Halt steht an `pc`
    struct Zaehler { k: Komponente, bp: Option<u16> }
    impl Backend for Zaehler {
        fn name(&self) -> &str { "Zaehler" }
        fn komponente(&self) -> Komponente { self.k }
        fn state(&mut self) -> RunState { RunState::Stopped }
        fn registers(&mut self) -> Result<Regs, String> { Ok(Regs { pc: self.bp.unwrap_or(0), ..Default::default() }) }
        fn read_mem(&mut self, _a: u16, len: usize) -> Result<Vec<u8>, String> { Ok(vec![0xEA; len]) }
        fn write_mem(&mut self, _a: u16, _d: &[u8]) -> Result<(), String> { Ok(()) }
        fn step(&mut self) -> Result<(), String> { Ok(()) }
        fn cont(&mut self) -> Result<(), String> { Ok(()) }
        fn can_pause(&self) -> bool { true }
        fn pause(&mut self) -> Result<(), String> { Ok(()) }
        fn set_breakpoint(&mut self, a: u16) -> Result<(), String> { self.bp = Some(a); Ok(()) }
        fn clear_breakpoint(&mut self, a: u16) -> Result<(), String> { if self.bp == Some(a) { self.bp = None; } Ok(()) }
        fn breakpoints(&self) -> Vec<u16> { self.bp.into_iter().collect() }
        fn last_hit(&mut self) -> Option<Hit> { self.bp.map(Hit::Exec) }
        fn stop(&mut self) {}
    }

    #[test]
    fn trefferzahl_nur_wo_sie_belegt_ist() {
        let cpu = vc_target::load_cpu(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data")), "6510").unwrap();
        let sitzung = |k| Session::new(Box::new(Zaehler { k, bp: None }), cpu.clone(), "c64".into(), Default::default());
        let belegt = |s: &Session| s.points_json().iter().map(|p| p["belegt"] == true).collect::<Vec<_>>();
        for (k, soll) in [(Komponente::Vice, true), (Komponente::Atari800, true), (Komponente::Fujisan, false), (Komponente::Xemu, false), (Komponente::Mega65Usb, false), (Komponente::Unbekannt, false)] {
            let mut s = sitzung(k);
            s.set_breakpoint(0x2000, true, None, 0).unwrap();
            assert_eq!(belegt(&s), [soll], "{k:?}");
        }
        // der zweite Punkt verdrängt den ersten: dessen Zahl ist nicht mehr belegt
        let mut s = sitzung(Komponente::Atari800);
        s.set_breakpoint(0x2000, true, None, 0).unwrap();
        s.set_breakpoint(0x3000, true, None, 0).unwrap();
        assert_eq!(belegt(&s), [false, true]);
    }

    #[test]
    fn geaendertes_ignorieren_zaehlt_neu() {
        let cpu = vc_target::load_cpu(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data")), "6510").unwrap();
        let mut s = Session::new(Box::new(Zaehler { k: Komponente::Vice, bp: None }), cpu, "c64".into(), Default::default());
        s.set_breakpoint(0x2000, true, None, 0).unwrap();
        s.tick();
        assert_eq!(s.points_json()[0]["hits"], 1);
        s.set_breakpoint(0x2000, true, None, 0).unwrap();           // unverändert erneut gesetzt: Zahl bleibt
        assert_eq!(s.points_json()[0]["hits"], 1);
        s.set_breakpoint(0x2000, true, None, 3).unwrap();
        assert_eq!(s.points_json()[0]["hits"], 0);
    }
}

