// SPDX-License-Identifier: GPL-3.0-or-later
//! Domänenmodell der Zielsysteme: je System 1..n Emulatoren (genau einer davon Standard), 0..n echte Maschinen und das
//! Standard-Startziel (Emulator oder eine Maschine). Reine Daten und Regeln – ohne Oberfläche und ohne Betriebssystemzugriffe
//! (Prozesse, Sockets, serielle Ports: siehe `platform`).
use std::collections::BTreeMap;
use std::sync::OnceLock;
use crate::settings::{expand_home, split_args, Machine, Settings};
use serde::{Deserialize, Serialize};

/// Eine Emulator-Sorte, die für ein System in Frage kommt
#[derive(Clone, Copy, Debug)]
pub struct EmuKind { pub id: &'static str, pub label: &'static str }

/// Ein unterstütztes 8-Bit-System
#[derive(Clone, Copy, Debug)]
pub struct SystemInfo {
    pub id: &'static str,
    /// Deutscher Quelltext (Schlüssel für `name()`); angezeigt wird immer `name()`
    pub name0: &'static str,
    /// Gruppe in der Navigation (Hersteller bzw. Kategorie)
    pub group0: &'static str,
    /// Kürzel für das Symbol
    pub badge: &'static str,
    pub cpu0: &'static str,
}

impl SystemInfo {
    /// Anzeigename in der gewählten Sprache
    pub fn name(&self) -> String {
        match self.id {
            "c64" => vc_i18n::t!("targets-commodore-64"), "c128" => vc_i18n::t!("targets-commodore-128"), "plus4" => vc_i18n::t!("targets-commodore-plus-4"),
            "atari8" => vc_i18n::t!("targets-atari-800-xl-xe"), _ => self.name0.to_string(),
        }
    }
    /// Gruppe in der Navigation in der gewählten Sprache
    pub fn group(&self) -> String {
        match self.group0 {
            "Commodore 8 Bit" => vc_i18n::t!("targets-commodore-8-bit"), "Atari 8 Bit" => vc_i18n::t!("targets-atari-8-bit"),
            "Next-Gen 8 Bit" => vc_i18n::t!("targets-next-gen-8-bit"), g => g.to_string(),
        }
    }
    /// Prozessor und Chips in der gewählten Sprache
    pub fn cpu(&self) -> String {
        match self.id {
            "c64" => vc_i18n::t!("targets-mos-6510-vic-ii-sid"), "c128" => vc_i18n::t!("targets-mos-8502-z80-vdc"), "plus4" => vc_i18n::t!("targets-mos-7501-8501-ted"),
            "vic20" => vc_i18n::t!("targets-mos-6502-vic"), "atari8" => vc_i18n::t!("targets-mos-6502c-antic-gtia-pokey"),
            "mega65" => vc_i18n::t!("targets-45gs02-vic-iv-40-mhz"), _ => self.cpu0.to_string(),
        }
    }
}

impl SystemInfo {
    /// Emulator-Sorten, die für dieses System in Frage kommen: aus dem Emulator-Katalog (`systems`, `systems_of`, `rank`, `labels`)
    pub fn kinds(&self) -> &'static [EmuKind] {
        // je Sprache ein Speicher (Englisch / alle anderen): die Namen der Sorten sind übersetzt
        static K: [OnceLock<BTreeMap<&'static str, Vec<EmuKind>>>; 2] = [OnceLock::new(), OnceLock::new()];
        let m = K[usize::from(vc_i18n::language() == vc_i18n::Lang::En)].get_or_init(|| SYSTEMS.iter().map(|s| (s.id, crate::emulators::kinds_of(s.id).into_iter().map(|(id, label)| EmuKind { id, label }).collect())).collect());
        m.get(self.id).map_or(&[], Vec::as_slice)
    }
    /// Sorten echter Maschinen, die sich für dieses System anbinden lassen (`ultimate64`, `mega65`): aus dem Katalog
    pub fn hardware(&self) -> &'static [&'static str] {
        static H: OnceLock<BTreeMap<&'static str, Vec<&'static str>>> = OnceLock::new();
        let m = H.get_or_init(|| SYSTEMS.iter().map(|s| (s.id, crate::emulators::hardware_of(s.id))).collect());
        m.get(self.id).map_or(&[], Vec::as_slice)
    }
}


/// Alle bekannten Systeme in der Reihenfolge der Navigation
pub const SYSTEMS: &[SystemInfo] = &[
    SystemInfo { id: "c64", name0: "Commodore 64", group0: "Commodore 8 Bit", badge: "C64", cpu0: "MOS 6510 · VIC-II · SID" },
    SystemInfo { id: "c128", name0: "Commodore 128", group0: "Commodore 8 Bit", badge: "128", cpu0: "MOS 8502 / Z80 · VDC" },
    SystemInfo { id: "plus4", name0: "Plus/4 / C16", group0: "Commodore 8 Bit", badge: "+4", cpu0: "MOS 7501/8501 · TED" },
    SystemInfo { id: "vic20", name0: "VC-20", group0: "Commodore 8 Bit", badge: "V20", cpu0: "MOS 6502 · VIC" },
    SystemInfo { id: "atari8", name0: "Atari 800 XL / XE", group0: "Atari 8 Bit", badge: "800", cpu0: "MOS 6502C · ANTIC · GTIA · POKEY" },
    SystemInfo { id: "mega65", name0: "MEGA65", group0: "Next-Gen 8 Bit", badge: "M65", cpu0: "45GS02 · VIC-IV · 40 MHz" },
];

/// System zur Kennung; die alte Kennung `c16` meint `plus4`
pub fn system(id: &str) -> Option<&'static SystemInfo> { let id = vc_target::canonical_id(id); SYSTEMS.iter().find(|s| s.id == id) }

/// Die im Release gelieferten Systeme (Target-Datei vorhanden), in der Reihenfolge der Navigation. Ohne Datenordner: alle.
pub fn installed_systems(data: Option<&std::path::Path>) -> Vec<&'static SystemInfo> { installed_systems_in(data, &crate::features::features()) }

/// Wie [`installed_systems`] mit ausdrücklich gegebener Release-Auswahl (für Tests und Oberflächen, die eine Auswahl durchreichen)
pub fn installed_systems_in(data: Option<&std::path::Path>, f: &crate::features::Features) -> Vec<&'static SystemInfo> {
    match data { Some(d) => SYSTEMS.iter().filter(|s| vc_target::target_available(d, s.id) && f.target(s.id)).collect(), None => SYSTEMS.iter().filter(|s| f.target(s.id)).collect() }
}

/// Anzeigename einer Emulator-Sorte
pub fn kind_label(kind: &str) -> &'static str { crate::emulators::kind_label(kind).unwrap_or("Emulator") }

/// Welche Art Hardware ist es? (Anzeige im Dialog)
pub fn hardware_label(kind: &str) -> String {
    match kind { "ultimate64" => vc_i18n::t!("targets-ultimate-64-ii-netzwerk"), "mega65" => vc_i18n::t!("targets-mega65-usb-oder-ethernet"), _ => vc_i18n::t!("targets-unbekannt") }
}

/// Ein Emulator für ein System
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EmulatorCfg {
    pub id: String,
    #[serde(default)] pub name: String,
    /// Sorte, siehe [`SystemInfo::kinds`]
    #[serde(default)] pub kind: String,
    /// Programm (leer = automatisch suchen); `~` wird aufgelöst
    #[serde(default)] pub path: String,
    /// Zusätzliche Startargumente, wie in der Shell geschrieben
    #[serde(default)] pub args: String,
    /// Ausgewählte Parameter aus dem Katalog (`data/args`), Kennung → Wert; `args` bleibt das freie Feld „weitere Parameter“
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")] pub opts: crate::args::Selection,
    /// atari800: Betriebssystem-ROM; Xemu: Ordner mit `MEGA65.ROM`
    #[serde(default)] pub rom: String,
    /// Standard-Emulator des Systems (höchstens einer je System)
    #[serde(default)] pub standard: bool,
}

/// Ein Zielsystem mit seinen Emulatoren und dem Standard-Startziel
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TargetCfg {
    pub system: String,
    #[serde(default)] pub emulators: Vec<EmulatorCfg>,
    /// Startziel bei F5: leer = Standard-Emulator, sonst die Kennung einer echten Maschine
    #[serde(default)] pub start_on: String,
}

/// Aufgelöster Emulator zum Starten: Sorte, Programm (`None` = automatisch suchen), Argumente und ROM
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ResolvedEmu {
    pub kind: String, pub path: Option<String>,
    /// freies Feld „weitere Parameter“, in Wörter zerlegt (Platzhalter noch nicht ersetzt); die fertige Liste liefert [`ResolvedEmu::launch_args`]
    pub args: Vec<String>,
    pub rom: Option<String>,
    /// Auswahl aus dem Katalog und das freie Feld im Wortlaut
    pub opts: crate::args::Selection, pub free: String,
}

impl ResolvedEmu {
    /// Wie [`ResolvedEmu::launch_args`] für den Debug-Start: ohne die Schalter, die der Debug-Start selbst für die Verbindung setzt
    pub fn debug_args(&self, ctx: &crate::args::ArgCtx) -> Result<Vec<String>, String> {
        let cat = crate::args::catalog_of_kind(&self.kind);
        Ok(crate::args::drop_debug_reserved(cat.as_deref(), self.launch_args(ctx)?))
    }
    /// Fertige Zusatzargumente für den Start: Katalogauswahl, dann das freie Feld, Platzhalter aus `ctx` ersetzt (Fehler als ein Text)
    pub fn launch_args(&self, ctx: &crate::args::ArgCtx) -> Result<Vec<String>, String> {
        let cat = crate::args::catalog_of_kind(&self.kind);
        crate::args::build(cat.as_deref(), &self.opts, &self.free, ctx).map_err(|e| vc_i18n::t!("targets-emulatorparameter-p1", p1 = e.join("; ")))
    }
}

fn non_empty(s: &str) -> Option<String> { let s = s.trim(); if s.is_empty() { None } else { Some(expand_home(s)) } }

/// Überschreibung der globalen Einstellungen durch ein Projekt, für ein System (siehe [`Settings::with_overrides`])
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ProjectOverride {
    pub system: String,
    /// Kennung eines Emulators des Systems, der für dieses Projekt Standard ist; leer = keine Überschreibung
    pub default_emulator: String,
    /// `@emulator` oder Kennung einer Maschine; leer = keine Überschreibung
    pub start_on: String,
}

impl EmulatorCfg {
    pub fn new(system: &str, kind: &str, existing: &[EmulatorCfg]) -> EmulatorCfg {
        let base = format!("{system}-{kind}");
        let id = std::iter::once(base.clone()).chain((2..).map(|n| format!("{base}-{n}"))).find(|id| !existing.iter().any(|e| &e.id == id)).unwrap_or(base);
        EmulatorCfg { id, name: kind_label(kind).into(), kind: kind.into(), standard: existing.is_empty(), ..Default::default() }
    }
    /// Eigener Name, sonst die Bezeichnung der Sorte; ein gespeicherter Vorgabename (egal in welcher Sprache angelegt) folgt der aktuellen Sprache
    pub fn display_name(&self) -> &str { let n = self.name.trim(); if n.is_empty() || crate::emulators::is_default_label(&self.kind, n) { kind_label(&self.kind) } else { n } }
    pub fn resolved(&self) -> ResolvedEmu {
        ResolvedEmu { kind: self.kind.clone(), path: non_empty(&self.path), args: split_args(&self.args), rom: non_empty(&self.rom), opts: self.opts.clone(), free: self.args.clone() }
    }
}

impl TargetCfg {
    pub fn standard_emulator(&self) -> Option<&EmulatorCfg> { self.emulators.iter().find(|e| e.standard).or(self.emulators.first()) }
    /// Genau ein Standard-Emulator, solange es Emulatoren gibt
    pub fn normalize(&mut self) {
        let pos = self.emulators.iter().position(|e| e.standard).unwrap_or(0);
        for (i, e) in self.emulators.iter_mut().enumerate() { e.standard = i == pos; }
    }
    pub fn set_standard(&mut self, id: &str) { if self.emulators.iter().any(|e| e.id == id) { for e in &mut self.emulators { e.standard = e.id == id; } } }
    pub fn add_emulator(&mut self, kind: &str) -> String { let e = EmulatorCfg::new(&self.system, kind, &self.emulators); let id = e.id.clone(); self.emulators.push(e); self.normalize(); id }
    pub fn remove_emulator(&mut self, id: &str) { self.emulators.retain(|e| e.id != id); self.normalize(); }
}

impl Settings {
    pub fn target(&self, system: &str) -> Option<&TargetCfg> { let system = vc_target::canonical_id(system); self.targets.iter().find(|t| t.system == system) }
    pub fn target_mut(&mut self, system: &str) -> Option<&mut TargetCfg> { let system = vc_target::canonical_id(system); self.targets.iter_mut().find(|t| t.system == system) }

    /// `c16` ist `plus4` mit 16 KB: Einstellungen unter der alten Kennung wandern zu `plus4`. Gibt es beide, gewinnt `plus4`;
    /// abweichende Emulatoren des C16-Eintrags kommen als weitere (nicht Standard) dazu, die Maschinen werden zusammengeführt.
    /// Liefert, ob etwas geändert wurde.
    pub fn merge_c16(&mut self) -> bool {
        let mut changed = false;
        for m in &mut self.machines { if m.target == "c16" { m.target = "plus4".into(); changed = true; } }
        if !self.targets.iter().chain(&self.hidden_targets).any(|t| t.system == "c16") { return changed; }
        let aktiv = self.targets.iter().any(|t| t.system == "c16" || t.system == "plus4");
        let mut alle: Vec<TargetCfg> = vec![];
        for list in [&mut self.targets, &mut self.hidden_targets] {
            let (weg, bleibt): (Vec<_>, Vec<_>) = std::mem::take(list).into_iter().partition(|t| t.system == "c16" || t.system == "plus4");
            *list = bleibt;
            alle.extend(weg);
        }
        alle.sort_by_key(|t| t.system != "plus4");   // `plus4` zuerst: er ist die Grundlage
        let mut alle = alle.into_iter();
        let Some(mut basis) = alle.next() else { return changed };
        basis.system = "plus4".into();
        for alt in alle {
            if basis.start_on.is_empty() && basis.emulators.is_empty() { basis.start_on = alt.start_on; }
            for mut e in alt.emulators {
                if basis.emulators.iter().any(|x| x.id == e.id || (x.kind == e.kind && x.path == e.path && x.args == e.args && x.rom == e.rom && x.opts == e.opts)) { continue; }
                e.standard = false;
                basis.emulators.push(e);
            }
        }
        basis.normalize();
        let list = if aktiv { &mut self.targets } else { &mut self.hidden_targets };
        list.push(basis);
        list.sort_by_key(|t| SYSTEMS.iter().position(|s| s.id == t.system).unwrap_or(usize::MAX));
        true
    }

    /// Nimmt ein System auf (mit seinem Standard-Emulator); die Reihenfolge folgt [`SYSTEMS`]
    pub fn add_target(&mut self, system: &str) {
        let Some(info) = system_info(system) else { return };
        if self.target(info.id).is_some() { return; }
        let mut t = TargetCfg { system: info.id.into(), ..Default::default() };
        if let Some(k) = info.kinds().first() { t.add_emulator(k.id); }
        self.targets.push(t);
        self.targets.sort_by_key(|t| SYSTEMS.iter().position(|s| s.id == t.system).unwrap_or(usize::MAX));
    }
    /// Entfernt ein System; seine Maschinen bleiben erhalten, werden aber keinem System mehr angezeigt und sind beim Start weiter wählbar
    pub fn remove_target(&mut self, system: &str) { let system = vc_target::canonical_id(system); self.targets.retain(|t| t.system != system); }

    pub fn machines_for<'a>(&'a self, system: &'a str) -> impl Iterator<Item = &'a Machine> + 'a { self.machines.iter().filter(move |m| m.system() == vc_target::canonical_id(system)) }

    /// Neue Kennung für eine Maschine
    pub fn next_machine_id(&self) -> String { (1..).map(|n| format!("m{n}")).find(|id| self.machine(id).is_none()).unwrap_or_default() }

    /// Legt eine Maschine für `system` an (Typ aus [`SystemInfo::hardware`]); liefert ihre Kennung
    /// Gibt es von dieser Sorte für das System schon einen Eintrag, in dem noch nichts eingetragen ist, wird kein zweiter gleich aussehender
    /// angelegt, sondern dessen Kennung geliefert (dev#127).
    pub fn add_machine(&mut self, system: &str, kind: &str) -> String {
        if let Some(m) = self.machines.iter().find(|m| m.kind == kind && m.target == system && m.host.trim().is_empty() && m.device.trim().is_empty() && m.eth_iface.trim().is_empty() && !m.eth_on) { return m.id.clone(); }
        let id = self.next_machine_id();
        let name = match kind { "mega65" => "MEGA65", _ => "Ultimate 64" };
        self.machines.push(Machine { id: id.clone(), name: name.into(), kind: kind.into(), target: system.into(), link: if kind == "mega65" { "auto".into() } else { String::new() }, ..Default::default() });
        id
    }
    /// Entfernt eine Maschine; war sie Startziel, gilt wieder der Emulator
    pub fn remove_machine(&mut self, id: &str) {
        let Some(weg) = self.machine_exact(id).cloned() else { return };
        self.machines.retain(|m| m.id != id);
        for t in &mut self.targets { if crate::mega65merge::meint(&t.start_on, &weg) { t.start_on.clear(); } }
    }

    /// Übernimmt die älteren, nach Programmen gegliederten Felder (`emulators`) in die Zielsysteme. Danach sind die alten Felder leer.
    /// Liefert, ob etwas geändert wurde.
    pub fn migrate_legacy(&mut self) -> bool {
        let mut changed = self.merge_c16();
        if self.targets.is_empty() {
            for info in SYSTEMS {
                let mut t = TargetCfg { system: info.id.into(), ..Default::default() };
                for k in info.kinds() {
                    // der schnelle VICE x64 hat in den alten Einstellungen keinen Platz; er kommt nur auf Wunsch dazu
                    // Denise (nur Starten) kommt ebenfalls nur auf Wunsch dazu
                    if k.id == "x64" || k.id == "denise" { continue; }
                    let id = t.add_emulator(k.id);
                    let (path, args, rom) = self.legacy_raw(k.id);
                    if let Some(e) = t.emulators.iter_mut().find(|e| e.id == id) { e.path = path; e.args = args; e.rom = rom; }
                }
                // Standard: der früher gewählte bzw. automatisch bevorzugte Emulator
                let want = if info.id == "atari8" { self.legacy_kind("atari8") } else { info.kinds()[0].id };
                let want = if info.id == "atari8" && want == "altirra" && self.emulators.altirra.path.trim().is_empty() && crate::launch::detect("altirra").is_none() { "atari800" } else { want };
                if let Some(e) = t.emulators.iter().find(|e| e.kind == want).map(|e| e.id.clone()) { t.set_standard(&e); }
                self.targets.push(t);
            }
            // Fujisan ist kein Emulator eines Zielsystems (nur Debugger): seine Einstellung bleibt hier stehen
            self.emulators = crate::settings::Emulators { fujisan: std::mem::take(&mut self.emulators.fujisan), ..Default::default() };
            changed = true;
        }
        for m in &mut self.machines { if m.target.is_empty() { m.target = m.system().into(); changed = true; } }
        for t in &mut self.targets { t.normalize(); }
        changed
    }

    /// Roh gespeicherte Werte der alten Felder: (Pfad, Argumente, ROM)
    fn legacy_raw(&self, kind: &str) -> (String, String, String) {
        let e = &self.emulators;
        match kind {
            "x64sc" => (e.vice.x64sc.clone(), e.vice.args.clone(), String::new()),
            "x128" => (e.vice.x128.clone(), e.vice.args.clone(), String::new()),
            "xplus4" => (e.vice.xplus4.clone(), e.vice.args.clone(), String::new()),
            "xvic" => (e.vice.xvic.clone(), e.vice.args.clone(), String::new()),
            "x64" => (String::new(), e.vice.args.clone(), String::new()),
            "atari800" => (e.atari800.path.clone(), e.atari800.args.clone(), e.atari800.os_rom.clone()),
            "altirra" => (e.altirra.path.clone(), e.altirra.args.clone(), String::new()),
            "xemu" => (e.xemu.path.clone(), e.xemu.args.clone(), e.xemu.rom_dir.clone()),
            _ => Default::default(),
        }
    }
    fn legacy(&self, kind: &str) -> ResolvedEmu {
        let (p, a, r) = self.legacy_raw(kind);
        ResolvedEmu { kind: kind.into(), path: non_empty(&p), args: split_args(&a), rom: non_empty(&r), opts: Default::default(), free: a }
    }
    /// Sorte, die ohne Zielsystem-Einstellungen für `system` gilt
    fn legacy_kind(&self, system: &str) -> &'static str {
        match system { "c128" => "x128", "plus4" | "c16" => "xplus4", "vic20" => "xvic", "pet" => "xpet", "mega65" => "xemu",
            "atari8" => if self.emulators.altirra.default_for_atari.trim() == "atari800" { "atari800" } else { "altirra" },
            _ => "x64sc" }
    }

    /// Die Einstellungen, wie sie für ein Projekt gelten: Standard-Emulator und Startziel der genannten Systeme sind überschrieben.
    /// Die Datei `settings.json` bleibt die Quelle der Wahrheit: unbekannte Kennungen (Emulator oder Maschine gelöscht) werden ignoriert,
    /// dann gilt der globale Wert. Zugangsdaten und Pfade kommen immer aus den globalen Einstellungen.
    pub fn with_overrides(&self, ov: &[ProjectOverride]) -> Settings {
        let mut s = self.clone();
        for o in ov {
            let maschine = s.machine(&o.start_on).map(|m| m.id.clone());
            let Some(t) = s.target_mut(&o.system) else { continue };
            if !o.default_emulator.is_empty() { t.set_standard(&o.default_emulator); }
            if o.start_on == "@emulator" { t.start_on.clear(); }
            else if let Some(id) = maschine { t.start_on = id; }
        }
        s
    }

    /// Die Einstellungen, wie sie in diesem Release wirken: Emulatoren und Maschinen abgewählter Anbindungen fehlen. Nur eine Sicht
    /// für Start, Debugger und Auswahlen: die Datei und die Entwürfe der Einstellungsseite behalten alles (ein volles Release findet es wieder).
    pub fn released(&self) -> Settings { self.released_in(&crate::features::features()) }
    /// Wie [`Settings::released`] für eine bestimmte Auswahl
    pub fn released_in(&self, f: &crate::features::Features) -> Settings {
        if f.is_all() { return self.clone(); }
        let mut s = self.clone();
        for t in &mut s.targets {
            t.emulators.retain(|e| crate::emulators::enabled_in(f, &e.kind));
            t.normalize();
            if t.start_on != "@emulator" && !t.start_on.is_empty() && !self.machine(&t.start_on).is_some_and(|m| crate::emulators::device_enabled_in(f, &m.kind)) { t.start_on.clear(); }
        }
        s.machines.retain(|m| crate::emulators::device_enabled_in(f, &m.kind));
        s
    }

    /// Emulator, mit dem `system` gestartet wird: der Standard-Emulator, sonst die alten Einstellungen
    pub fn emulator_for(&self, system: &str) -> ResolvedEmu {
        match self.target(system).and_then(|t| t.standard_emulator()) {
            Some(e) => e.resolved(),
            None => self.legacy(self.legacy_kind(system)),
        }
    }
    /// Emulator einer bestimmten Sorte für `system` (z. B. atari800 für den Debugger), der Standard bevorzugt
    pub fn emulator_of_kind(&self, system: &str, kind: &str) -> ResolvedEmu {
        let t = self.target(system);
        let found = t.and_then(|t| t.emulators.iter().filter(|e| e.kind == kind).max_by_key(|e| e.standard));
        match found { Some(e) => e.resolved(), None => self.legacy(kind) }
    }

    /// VICE-Emulator für `system`: der Standard-Emulator, wenn er zu VICE gehört, sonst der VICE des Systems
    pub fn vice_for(&self, system: &str) -> ResolvedEmu {
        let e = self.emulator_for(system);
        if matches!(e.kind.as_str(), "x64sc" | "x64" | "x128" | "xplus4" | "xvic" | "xpet") { return e; }
        self.emulator_of_kind(system, match system { "c128" => "x128", "plus4" | "c16" => "xplus4", "vic20" => "xvic", "pet" => "xpet", _ => "x64sc" })
    }

    /// Echte Maschine für den Start: `run_on` ist die Wahl in der Werkzeugleiste (leer = Standard des Systems, `@emulator` = Emulator,
    /// sonst Kennung einer Maschine). `None` heißt: im Emulator starten.
    pub fn start_machine(&self, run_on: &str, system: &str) -> Option<&Machine> {
        match run_on {
            "@emulator" => None,
            "" => self.target(system).filter(|t| !t.start_on.is_empty()).and_then(|t| self.machine(&t.start_on)),
            id => self.machine(id),
        }
    }
}

fn system_info(id: &str) -> Option<&'static SystemInfo> { system(id) }

#[cfg(test)]
mod override_tests {
    use super::*;

    #[test] fn pet_startet_in_xpet() {
        let s = Settings::default();
        assert_eq!(s.vice_for("pet").kind, "xpet");
        assert_eq!(s.vice_for("c64").kind, "x64sc");
    }

    fn settings() -> Settings {
        let mut s = Settings::default();
        s.add_target("atari8");
        let t = s.target_mut("atari8").unwrap();
        let second = t.add_emulator("atari800");
        assert_eq!(t.standard_emulator().unwrap().kind, "altirra");
        s.add_machine("atari8", "ultimate64");
        let _ = second;
        s
    }

    #[test]
    fn ohne_ueberschreibung_gilt_global() {
        let s = settings();
        assert_eq!(s.with_overrides(&[]), s);
        let o = ProjectOverride { system: "c64".into(), default_emulator: "x".into(), start_on: "m1".into() };
        assert_eq!(s.with_overrides(&[o]), s);   // System nicht eingerichtet: nichts zu überschreiben
    }

    #[test]
    fn standard_emulator_wird_ueberschrieben() {
        let s = settings();
        let id = s.target("atari8").unwrap().emulators.iter().find(|e| e.kind == "atari800").unwrap().id.clone();
        let eff = s.with_overrides(&[ProjectOverride { system: "atari8".into(), default_emulator: id, start_on: String::new() }]);
        assert_eq!(eff.emulator_for("atari8").kind, "atari800");
        assert_eq!(s.emulator_for("atari8").kind, "altirra");   // global unverändert
        // unbekannte Kennung: globaler Standard bleibt
        let eff = s.with_overrides(&[ProjectOverride { system: "atari8".into(), default_emulator: "gibt-es-nicht".into(), start_on: String::new() }]);
        assert_eq!(eff.emulator_for("atari8").kind, "altirra");
    }

    #[test]
    fn startziel_wird_ueberschrieben() {
        let mut s = settings();
        s.target_mut("atari8").unwrap().start_on = "m1".into();
        assert_eq!(s.start_machine("", "atari8").map(|m| m.id.as_str()), Some("m1"));
        // Projekt: lieber im Emulator
        let eff = s.with_overrides(&[ProjectOverride { system: "atari8".into(), default_emulator: String::new(), start_on: "@emulator".into() }]);
        assert!(eff.start_machine("", "atari8").is_none());
        // global Emulator, Projekt: Maschine
        s.target_mut("atari8").unwrap().start_on.clear();
        let eff = s.with_overrides(&[ProjectOverride { system: "atari8".into(), default_emulator: String::new(), start_on: "m1".into() }]);
        assert_eq!(eff.start_machine("", "atari8").map(|m| m.id.as_str()), Some("m1"));
        // gelöschte Maschine: globaler Wert
        let eff = s.with_overrides(&[ProjectOverride { system: "atari8".into(), default_emulator: String::new(), start_on: "m9".into() }]);
        assert!(eff.start_machine("", "atari8").is_none());
        // die Wahl in der Werkzeugleiste (run_on) schlägt weiterhin alles
        assert!(eff.start_machine("@emulator", "atari8").is_none());
    }
}

#[cfg(test)]
mod release_tests {
    use super::*;
    use crate::features::Features;

    fn full() -> Settings {
        let mut s = Settings::default();
        s.add_target("atari8"); s.add_target("c64"); s.add_target("mega65");
        s.add_machine("c64", "ultimate64"); s.add_machine("mega65", "mega65");
        s.target_mut("c64").unwrap().start_on = "m1".into();
        s
    }

    #[test]
    fn ohne_auswahl_bleibt_alles() {
        let s = full();
        assert_eq!(s.released_in(&Features::all()), s);
    }

    #[test]
    fn nur_vice_blendet_alles_andere_aus_und_laesst_die_datei_unberuehrt() {
        let s = full();
        let f = Features::from_json(r#"{"format":1,"links":["vice"]}"#);
        let r = s.released_in(&f);
        assert!(r.target("atari8").unwrap().emulators.is_empty(), "weder Altirra noch atari800");
        assert!(r.target("mega65").unwrap().emulators.is_empty(), "kein Xemu");
        assert_eq!(r.target("c64").unwrap().emulators.iter().map(|e| e.kind.as_str()).collect::<Vec<_>>(), ["x64sc"]);
        assert!(r.machines.is_empty(), "keine Ultimate, kein MEGA65-Gerät");
        assert_eq!(r.target("c64").unwrap().start_on, "", "Startziel auf eine abgewählte Maschine fällt auf den Emulator zurück");
        // die Sicht ändert das Original nicht: ein volles Release findet alles wieder
        assert_eq!(s.machines.len(), 2);
        assert_eq!(s.target("atari8").unwrap().emulators.len(), 1);
        assert_eq!(s.target("c64").unwrap().start_on, "m1");
        // Standard rückt auf den ersten sichtbaren Emulator
        let mut s2 = full();
        s2.target_mut("atari8").unwrap().add_emulator("atari800");
        let only800 = Features::from_json(r#"{"format":1,"links":["atari800"]}"#);
        let r2 = s2.released_in(&only800);
        assert_eq!(r2.emulator_for("atari8").kind, "atari800");
        assert!(r2.target("atari8").unwrap().emulators[0].standard);
    }
}

#[cfg(test)]
mod tests_auswahl {
    use super::*;
    use crate::features::Features;

    /// Selbsttest mit Mindestauswahl (Konzept Release-Auswahl, Abschnitt 9): drei Auswahlen wie die Testdateien unter `tools/testdata`.
    /// Was ohne Fenster prüfbar ist, zeigt nichts Abgewähltes: Hilfeseiten, Anbindungen, Zielsysteme (Liste im Assistenten und bei „Zielsystem hinzufügen“).
    #[test]
    fn mindestauswahl_zeigt_nichts_abgewaehltes() {
        const ALLE_STUDIOS: &str = r#""studios":["sprite","char","screen","tiles","palette","tracker","play","disk","memmap"]"#;
        let ide_c64 = Features::from_json(&format!(r#"{{"format":1,"ide":true,{ALLE_STUDIOS},"links":[],"targets":["c64"],"examples":[]}}"#));
        let ide_atari = Features::from_json(r#"{"format":1,"ide":true,"studios":[],"links":["atari800"],"targets":["atari8"],"examples":["EX-HELLO"]}"#);
        let ohne_ide = Features::from_json(&format!(r#"{{"format":1,"ide":false,{ALLE_STUDIOS}}}"#));
        let ids = |f: &Features| installed_systems_in(None, f).iter().map(|s| s.id).collect::<Vec<_>>();

        // IDE + C64, kein Emulator, keine Hardware: nur das C64 als Ziel, keine Anbindung, kein Debugger, kein Live-Bild, alle Studios
        assert_eq!(ids(&ide_c64), ["c64"]);
        assert!(!ide_c64.any_debugger() && !ide_c64.any_live_image() && !ide_c64.target("atari8") && !ide_c64.any_examples());
        assert!(crate::emulators::available_in(&ide_c64).is_empty());
        assert!(!crate::help::visible_with("emulators", &ide_c64) && !crate::help::visible_with("mega65", &ide_c64) && crate::help::visible_with("sprite", &ide_c64));

        // IDE + Atari, keine Studios, nur atari800: Debugger ja, Live-Bild nein, nur das Atari-Ziel, keine Studio-Hilfe
        assert_eq!(ids(&ide_atari), ["atari8"]);
        assert!(ide_atari.any_debugger() && !ide_atari.any_live_image());
        assert!(crate::help::visible_with("emulators", &ide_atari) && !crate::help::visible_with("sprite", &ide_atari) && !crate::help::visible_with("tracker", &ide_atari) && !crate::help::visible_with("vic20", &ide_atari));
        assert_eq!(crate::emulators::available_in(&ide_atari).iter().map(|e| e.id.as_str()).collect::<Vec<_>>(), ["atari800"]);

        // ohne IDE: keine Studios, auch wenn Studios „gewählt“ stehen; die Studio-Hilfe fehlt
        assert!(!ohne_ide.studio("sprite") && !crate::help::visible_with("sprite", &ohne_ide));

        // PET: nie ein Ziel der Oberfläche, bei keiner Auswahl
        assert!(!SYSTEMS.iter().any(|s| s.id == "pet"));
        assert!(!installed_systems_in(None, &Features::all()).iter().any(|s| s.id == "pet"));
    }
}

#[cfg(test)]
mod c16_einstellungen {
    use super::*;
    fn cfg(system: &str, id: &str, pfad: &str) -> TargetCfg { TargetCfg { system: system.into(), emulators: vec![EmulatorCfg { id: id.into(), kind: "xplus4".into(), path: pfad.into(), standard: true, ..Default::default() }], ..Default::default() } }

    #[test]
    fn nur_c16_wird_plus4() {
        let mut s = Settings::default();
        s.targets.push(cfg("c16", "c16-xplus4", "/x/xplus4"));
        s.machines.push(Machine { id: "m1".into(), target: "c16".into(), ..Default::default() });
        assert!(s.merge_c16());
        assert_eq!(s.targets.len(), 1);
        assert_eq!((s.targets[0].system.as_str(), s.targets[0].emulators[0].id.as_str()), ("plus4", "c16-xplus4"));
        assert_eq!(s.machines[0].target, "plus4");
        assert_eq!(s.emulator_for("c16").path.as_deref(), Some("/x/xplus4"), "die alte Kennung findet den Eintrag");
        assert!(!s.merge_c16(), "zweiter Lauf ändert nichts");
    }
    #[test]
    fn beide_plus4_gewinnt() {
        let mut s = Settings::default();
        s.targets.push(cfg("c16", "c16-xplus4", "/alt/xplus4"));
        s.targets.push(cfg("plus4", "plus4-xplus4", "/neu/xplus4"));
        assert!(s.merge_c16());
        assert_eq!(s.targets.len(), 1);
        assert_eq!(s.emulator_for("plus4").path.as_deref(), Some("/neu/xplus4"));
        assert_eq!(s.targets[0].emulators.iter().map(|e| (e.id.as_str(), e.standard)).collect::<Vec<_>>(), [("plus4-xplus4", true), ("c16-xplus4", false)]);
    }
    #[test]
    fn nur_plus4_bleibt() {
        let mut s = Settings::default();
        s.targets.push(cfg("plus4", "plus4-xplus4", "/neu/xplus4"));
        let vorher = s.clone();
        assert!(!s.merge_c16());
        assert_eq!(s, vorher);
    }
}
