// SPDX-License-Identifier: GPL-3.0-or-later
//! Die BASIC-Sicht einer Debug-Sitzung: Haltepunkte nach Zeilennummer, Schritte und das Zustandsabbild. Alles läuft über Haltepunkte mit
//! Bedingung am Verteiler des Interpreters ([`vc_emu::Backend::set_breakpoint_if`]); der Host prüft jeden Halt noch einmal selbst.
use super::ausdruck::{Atom, Ausdruck, Speicher};
use super::daten::Daten;
use super::decoder::{self, Rahmen, Wert, Zeile};
use super::karte::{spalte, Karte};
use serde::Serialize;
use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::time::{Duration, Instant};
use vc_emu::{Backend, Bedingung, Hit, RunState};

/// Höchstens so viele Elemente je Feld werden gezeigt
pub const FELD_GRENZE: usize = 256;
/// Länge des Anweisungsverlaufs
pub const VERLAUF_GRENZE: usize = 200;

/// Wo die Maschine steht
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Ebene {
    #[default]
    Laeuft,
    /// an der Grenze zwischen zwei Anweisungen
    Anweisung,
    /// mitten in einer Anweisung (Pause, etwa bei `INPUT`)
    Mitten,
    /// eigener Maschinencode (`SYS`, `#asm`)
    Maschine,
    /// kein Programm läuft (Direktmodus)
    Direkt,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Default)]
pub struct Position {
    pub nr: u32,
    /// Nummer der Anweisung in der Zeile, ab 1
    pub anweisung: usize,
    /// hinter so vielen `THEN` der Anweisung
    pub nach_then: usize,
    pub datei: Option<String>,
    pub zeile: usize,
    /// Zeichenbereich der Anweisung in der Quellzeile
    pub spalte: Option<(usize, usize)>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Aufruf {
    /// `gosub` oder `for`
    pub art: &'static str,
    pub pos: Position,
    /// Schleifenvariable, Grenze und Schritt (`for`)
    pub variable: Option<String>,
    pub bis: Option<String>,
    pub schritt: Option<String>,
    /// Wert der Schleifenvariablen
    pub wert: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Element { pub index: Vec<usize>, pub wert: String }

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Variable {
    /// Name wie im Quelltext (lang bei `#longnames`, sonst der Name im Programm)
    pub name: String,
    /// Name im Programm
    pub kurz: String,
    /// `num`, `int`, `str`, `fn`
    pub art: &'static str,
    /// Wert; bei Feldern leer
    pub wert: String,
    /// Dimensionsgrößen (leer: einfache Variable)
    pub dims: Vec<usize>,
    pub elemente: Vec<Element>,
    /// Länge und Speicherort eines Strings
    pub laenge: Option<u8>,
    pub adresse: Option<u16>,
    /// geändert seit dem vorigen Halt
    pub geaendert: bool,
}

/// Haltepunkt nach Zeilennummer, wie ihn die Liste zeigt
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Punkt {
    #[serde(flatten)]
    pub pos: Position,
    pub cond: Option<String>,
    /// so viele Durchläufe der Zeile läuft das Programm vorbei
    pub ignore: u32,
    pub hits: u32,
}

/// Haltepunkt im Emulator samt Bedingung und Zähler
struct Halt { cp: u32, bed: Option<Ausdruck>, ignorieren: u32, treffer: u32 }

#[derive(Debug, Clone, PartialEq, Serialize, Default)]
pub struct Stand {
    pub ebene: Ebene,
    /// ROM-Erkennung: `bestaetigt`, `unbestaetigt` (Signatur passt) oder `unbekannt` (dann nur die Maschinenebene)
    pub rom: &'static str,
    pub pos: Option<Position>,
    pub aufruf: Vec<Aufruf>,
    pub variablen: Vec<Variable>,
    /// Das Programm im Speicher weicht vom Build ab (`NEW`, `LOAD`, eingetippte Zeilen)
    pub abweichung: bool,
    /// Das Programm ist zu Ende (`READY.`)
    pub beendet: bool,
    /// Positionen der eigenen Halte, neueste zuletzt
    pub verlauf: Vec<Position>,
    /// Haltepunkte nach Zeilennummer
    pub punkte: Vec<Punkt>,
    /// Eine Bedingung ließ sich beim letzten Halt nicht auswerten
    pub fehler: Option<String>,
    /// Anweisungsweise oder zeilenweise schreiten
    pub zeilenschritt: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Art {
    Anweisung,
    /// bis zu einer anderen Zeile; `ueber`: Unterprogramme als Ganzes
    Zeile { start: u32, ueber: bool },
    /// Stack-Stand, ab dem wieder gehalten wird (`None`: nächste Anweisung)
    Ueber(Option<u8>),
    Raus(u8),
    Bis(u32),
}

struct Auftrag { art: Art, cp: u32, /** Zeilen ab hier sind erzeugt; die Bedingung überspringt sie */ erzeugtes_uebersprungen: bool }

struct Kopf { curlin: u16, txtptr: u16, port: u8, zp: Vec<u8> }

pub struct BasicDebug {
    daten: Daten,
    karte: Karte,
    zeilen: Vec<Zeile>,
    /// BASIC-Text des Builds (ohne Ladeadresse, bis zum Ende-Link)
    text: Vec<u8>,
    quellen: HashMap<String, Vec<String>>,
    dialekt: vc_basic::Dialect,
    rom: &'static str,
    punkte: BTreeMap<u32, Halt>,
    /// Fehler der zuletzt ausgewerteten Bedingung
    bed_fehler: Option<String>,
    ende_cp: Option<u32>,
    /// einmaliger Haltepunkt an der ersten Anweisung: erst danach bedeutet `READY.` das Ende
    start_cp: Option<u32>,
    auftrag: Option<Auftrag>,
    /// nach einem Fortsetzen: der nächste Halt ist neu
    laeuft: bool,
    /// seit wann die Maschine steht, ohne dass ein eigener Haltepunkt getroffen wurde
    fremd: Option<Instant>,
    gestartet: bool,
    beendet: bool,
    zeilenschritt: bool,
    verlauf: Vec<(u16, u16)>,
    vorher: Option<HashMap<String, String>>,
    stand: Stand,
}

const DIREKT: u8 = 0xFF;
const FREMD_FRIST: Duration = Duration::from_millis(500);

impl BasicDebug {
    /// Sitzung anlegen: ROM erkennen und die Haltepunkte für Programmbeginn und -ende setzen. `pruefen = false` nur für Attrappen ohne ROM.
    pub fn neu(b: &mut dyn Backend, daten: Vec<Daten>, karte: Karte, prg: &[u8], quellen: HashMap<String, Vec<String>>, data_dir: &Path, pruefen: bool) -> Result<BasicDebug, String> {
        let dialekt = vc_basic::Dialect::load(data_dir, "cbm_v2")?;
        let zeilen = decoder::zeilen(prg);
        let ende = 2 + decoder::text_laenge(prg);
        let text = prg.get(2..ende.min(prg.len())).unwrap_or(&[]).to_vec();
        let lauf = b.state() == RunState::Running;
        let (daten, rom) = match erkennen(b, &daten, pruefen) {
            Some(x) => x,
            None => (daten.into_iter().next().ok_or_else(|| vc_i18n::t!("basicdbg-keine-datendatei"))?, "unbekannt"),
        };
        let mut s = BasicDebug { daten, karte, zeilen, text, quellen, dialekt, rom, punkte: BTreeMap::new(), bed_fehler: None, ende_cp: None, start_cp: None, auftrag: None, laeuft: false, fremd: None, gestartet: false, beendet: false, zeilenschritt: false, verlauf: vec![], vorher: None, stand: Stand { rom, ..Default::default() } };
        if rom != "unbekannt" {
            s.ende_cp = Some(b.set_breakpoint_if(s.daten.ende, None)?);
            s.start_setzen(b)?;
        }
        // jeder Befehl hält VICE an: der Lauf geht weiter
        if lauf { b.cont()?; s.laeuft = true; }
        Ok(s)
    }

    pub fn bereit(&self) -> bool { self.rom != "unbekannt" }
    /// Der Aufrufer hat die Maschine selbst losfahren lassen (Autostart): Halte ab jetzt prüfen
    pub fn losgelaufen(&mut self) { self.laeuft = true; self.stand.ebene = Ebene::Laeuft; }
    /// Adressen, deren Halte dieser Debugger deutet (nicht der Assembler-Debugger)
    pub fn orte(&self) -> Vec<u16> { if self.bereit() { vec![self.daten.anweisung, self.daten.ende] } else { vec![] } }
    /// Läuft das Programm aus Sicht des BASIC-Debuggers (auch während Halte geprüft werden)?
    pub fn laeuft(&self) -> bool { self.laeuft }
    pub fn stand(&self) -> &Stand { &self.stand }
    pub fn karte(&self) -> &Karte { &self.karte }
    /// nur für Tests: Herkunft ändern
    pub fn karte_mut(&mut self) -> &mut Karte { &mut self.karte }
    /// Steht ein Schritt oder Lauf aus, dessen Halt kurz bevorstehen kann? (Dann lohnt häufiges Nachsehen.)
    pub fn schritt_offen(&self) -> bool { self.auftrag.is_some() }
    /// Liegt der Halt im BASIC (Schritte gelten dann Anweisungen) oder im Maschinencode (Schritte gelten Befehlen)?
    pub fn im_basic(&self) -> bool { self.bereit() && matches!(self.stand.ebene, Ebene::Anweisung | Ebene::Mitten) }

    fn start_setzen(&mut self, b: &mut dyn Backend) -> Result<(), String> {
        if self.start_cp.is_some() { return Ok(()); }
        let Some(z) = self.zeilen.first() else { return Ok(()) };
        let bed = self.am_anfang(z);
        self.start_cp = Some(b.set_breakpoint_if(self.daten.anweisung, Some(&bed))?);
        Ok(())
    }
    /// „in Zeile `z` an ihrer ersten Anweisung“
    fn am_anfang(&self, z: &Zeile) -> Bedingung { Bedingung::Und(vec![Bedingung::wort(self.daten.curlin, z.nr), Bedingung::wort(self.daten.txtptr, z.erste_anweisung())]) }

    /// Befehl, der einen laufenden Emulator nicht stehen lässt
    fn ohne_halt<T>(&mut self, b: &mut dyn Backend, f: impl FnOnce(&mut Self, &mut dyn Backend) -> Result<T, String>) -> Result<T, String> {
        let lauf = b.state() == RunState::Running;
        let r = f(self, b);
        if lauf { b.cont()?; }
        r
    }

    /// Gibt es zu dieser Zeilennummer eine Programmzeile, an der man halten kann?
    pub fn haltbar(&self, nr: u32) -> bool { self.bereit() && !self.karte.erzeugt(nr) && self.zeilen.iter().any(|z| z.nr as u32 == nr) }
    pub fn haltepunkte(&self) -> Vec<u32> { self.punkte.keys().copied().collect() }

    pub fn haltepunkt(&mut self, b: &mut dyn Backend, nr: u32, an: bool) -> Result<(), String> {
        if an && self.punkte.contains_key(&nr) || !an && !self.punkte.contains_key(&nr) { return Ok(()); }
        if an && !self.haltbar(nr) { return Err(vc_i18n::t!("basicdbg-zeile-nicht-haltbar", nr = nr)); }
        self.ohne_halt(b, |s, b| {
            if an {
                let z = s.zeilen.iter().find(|z| z.nr as u32 == nr).cloned().ok_or_else(|| vc_i18n::t!("basicdbg-zeile-nicht-haltbar", nr = nr))?;
                let cp = b.set_breakpoint_if(s.daten.anweisung, Some(&s.am_anfang(&z)))?;
                s.punkte.insert(nr, Halt { cp, bed: None, ignorieren: 0, treffer: 0 });
            } else if let Some(h) = s.punkte.remove(&nr) { b.clear_breakpoint_id(h.cp)?; }
            Ok(())
        })?;
        self.stand.punkte = self.punktliste();
        Ok(())
    }

    /// Haltepunkt auf der Zeile setzen (falls noch keiner da ist) und seine Bedingung und den Ignorier-Zähler bestimmen. Die Bedingung prüft der Host:
    /// der Emulator hält dafür bei jedem Durchlauf der Zeile an.
    pub fn punkt_setzen(&mut self, b: &mut dyn Backend, nr: u32, bed: Option<Ausdruck>, ignorieren: u32) -> Result<(), String> {
        self.haltepunkt(b, nr, true)?;
        if let Some(h) = self.punkte.get_mut(&nr) { h.bed = bed; h.ignorieren = ignorieren; h.treffer = 0; }
        self.stand.punkte = self.punktliste();
        Ok(())
    }

    fn punktliste(&self) -> Vec<Punkt> {
        self.punkte.iter().map(|(nr, h)| Punkt { pos: self.position_zeile(*nr), cond: h.bed.as_ref().map(|a| a.quelle.clone()), ignore: h.ignorieren, hits: h.treffer }).collect()
    }

    /// Hält der Zeilen-Haltepunkt an diesem Durchlauf? Wie bei den Assembler-Punkten zählt jeder Durchlauf der Zeile als Treffer; die ersten
    /// `ignorieren` werden übersprungen, danach entscheidet die Bedingung. Ein Fehler in ihr hält an und wird gemeldet.
    fn punkt_haelt(&mut self, b: &mut dyn Backend, nr: u32, k: &Kopf) -> bool {
        let Some(h) = self.punkte.get_mut(&nr) else { return false };
        h.treffer = h.treffer.saturating_add(1);
        // das Abbild entsteht erst beim nächsten Halt: die Zahl der Liste wächst auch, wenn das Programm weiterläuft
        if let Some(p) = self.stand.punkte.iter_mut().find(|p| p.pos.nr == nr) { p.hits = h.treffer; }
        if h.treffer <= h.ignorieren { return false; }
        let Some(a) = &h.bed else { return true };
        match a.gilt(&mut Werte { b, daten: &self.daten, zp: &k.zp, skalare: None, felder: None }) {
            Ok(x) => x,
            Err(e) => { self.bed_fehler = Some(vc_i18n::t!("basicdbg-bed-fehler", nr = nr, detail = &e)); true }
        }
    }

    pub fn zeilenschritt_setzen(&mut self, an: bool) { self.zeilenschritt = an; self.stand.zeilenschritt = an; }

    fn auftrag_loeschen(&mut self, b: &mut dyn Backend) -> Result<(), String> {
        if let Some(a) = self.auftrag.take() { b.clear_breakpoint_id(a.cp)?; }
        Ok(())
    }
    fn losfahren(&mut self, b: &mut dyn Backend) -> Result<(), String> {
        self.laeuft = true; self.fremd = None; self.bed_fehler = None; self.stand.fehler = None;
        self.stand.ebene = Ebene::Laeuft; self.stand.pos = None; self.stand.aufruf.clear();
        b.cont()
    }

    pub fn weiter(&mut self, b: &mut dyn Backend) -> Result<(), String> { self.auftrag_loeschen(b)?; self.losfahren(b) }

    pub fn pause(&mut self, b: &mut dyn Backend) -> Result<(), String> {
        b.pause()?;
        self.auftrag_loeschen(b)?;
        self.laeuft = false; self.fremd = None;
        self.lesen(b)
    }

    fn bedingung_fuer(&self, art: Art) -> Option<Bedingung> {
        let z = |nr: u32| self.zeilen.iter().find(|z| z.nr as u32 == nr);
        match art {
            Art::Anweisung | Art::Ueber(None) => None,
            Art::Ueber(Some(sp)) | Art::Raus(sp) => Some(Bedingung::SpAb(sp)),
            // zeilenweise über Unterprogramme: jede Anweisung prüfen, der Host unterscheidet die Zeilen
            Art::Zeile { ueber: true, .. } => None,
            Art::Zeile { start, .. } => z(start).map(|z| Bedingung::Oder(vec![Bedingung::wort_nicht(self.daten.curlin, z.nr), Bedingung::wort(self.daten.txtptr, z.erste_anweisung())])),
            Art::Bis(nr) => z(nr).map(|z| self.am_anfang(z)),
        }
    }

    fn auftrag_setzen(&mut self, b: &mut dyn Backend, art: Art) -> Result<(), String> {
        self.auftrag_loeschen(b)?;
        let bed = self.bedingung_fuer(art);
        let cp = b.set_breakpoint_if(self.daten.anweisung, bed.as_ref())?;
        self.auftrag = Some(Auftrag { art, cp, erzeugtes_uebersprungen: false });
        Ok(())
    }

    fn starten_schritt(&mut self, b: &mut dyn Backend, art: Art) -> Result<(), String> {
        if !self.bereit() { return Err(vc_i18n::t!("basicdbg-rom-unbekannt").into()); }
        if b.state() == RunState::Running { return Err(vc_i18n::t!("rest-debug-emulator-laeuft").into()); }
        self.auftrag_setzen(b, art)?;
        self.losfahren(b)
    }

    fn kopf(&mut self, b: &mut dyn Backend) -> Result<Kopf, String> {
        let zp = b.read_mem(0, 0x80)?;
        if zp.len() < 0x80 { return Err(vc_i18n::t!("rest-debug-speicher-nicht-lesbar").into()); }
        let w = |a: u16| u16::from_le_bytes([zp[a as usize], zp[a as usize + 1]]);
        Ok(Kopf { curlin: w(self.daten.curlin), txtptr: w(self.daten.txtptr), port: zp[1], zp })
    }

    /// Stack-Stand, den die aktuelle Anweisung hat, falls sie ein Unterprogramm ruft (dann läuft „Über“ bis dorthin zurück)
    fn ueber_stand(&mut self, b: &mut dyn Backend) -> Result<Option<u8>, String> {
        let k = self.kopf(b)?;
        let z = self.zeilen.iter().find(|z| z.nr == k.curlin);
        Ok(if z.is_some_and(|z| decoder::ruft_unterprogramm(z, k.txtptr, &self.daten.token)) { Some(b.registers()?.sp) } else { None })
    }

    pub fn hinein(&mut self, b: &mut dyn Backend) -> Result<(), String> {
        let art = match (self.zeilenschritt, &self.stand.pos) { (true, Some(p)) => Art::Zeile { start: p.nr, ueber: false }, _ => Art::Anweisung };
        self.starten_schritt(b, art)
    }

    pub fn ueber(&mut self, b: &mut dyn Backend) -> Result<(), String> {
        if !self.bereit() || b.state() == RunState::Running { return self.starten_schritt(b, Art::Anweisung); }
        let art = match (self.zeilenschritt, self.stand.pos.as_ref().map(|p| p.nr)) {
            (true, Some(start)) => Art::Zeile { start, ueber: true },
            _ => Art::Ueber(self.ueber_stand(b)?),
        };
        // zeilenweise über einen Aufruf: erst zurück auf den Stack-Stand, danach wird weiter geprüft
        if let Art::Zeile { .. } = art {
            if let Some(sp) = self.ueber_stand(b)? {
                self.auftrag_loeschen(b)?;
                let cp = b.set_breakpoint_if(self.daten.anweisung, Some(&Bedingung::SpAb(sp)))?;
                self.auftrag = Some(Auftrag { art, cp, erzeugtes_uebersprungen: false });
                return self.losfahren(b);
            }
        }
        self.starten_schritt(b, art)
    }

    pub fn raus(&mut self, b: &mut dyn Backend) -> Result<(), String> {
        if b.state() == RunState::Running { return Err(vc_i18n::t!("rest-debug-emulator-laeuft").into()); }
        let seite = b.read_mem(0x100, 0x100)?;
        let sp = b.registers()?.sp;
        let boden = decoder::rahmen(&seite, sp, &self.zeilen, &self.daten.token).iter().find_map(|r| match r { Rahmen::Gosub { boden, .. } => Some(*boden), _ => None }).ok_or_else(|| vc_i18n::t!("basicdbg-kein-unterprogramm"))?;
        // nach `RETURN` steht der Stack wieder dort, wo der `GOSUB` ausgeführt wurde: am Boden seines Eintrags
        self.starten_schritt(b, Art::Raus(boden.min(0xFF) as u8))
    }

    /// Bis zum Anfang dieser Zeile laufen
    pub fn bis_zeile(&mut self, b: &mut dyn Backend, nr: u32) -> Result<(), String> {
        if !self.haltbar(nr) { return Err(vc_i18n::t!("basicdbg-zeile-nicht-haltbar", nr = nr)); }
        let lauf = b.state() == RunState::Running;
        self.auftrag_setzen(b, Art::Bis(nr))?;
        if lauf { b.cont() } else { self.losfahren(b) }
    }

    /// Nach einem Halt: prüfen, ob er gilt, sonst weiterlaufen; höchstens `budget` lang. `true`: die Maschine steht und das Abbild ist neu.
    pub fn bearbeiten(&mut self, b: &mut dyn Backend, budget: Duration) -> Result<bool, String> {
        // nach einem Fehler (etwa verlorene Verbindung) nicht in jeder Runde erneut melden
        self.pruefen_bis(b, budget).inspect_err(|_| self.laeuft = false)
    }

    fn pruefen_bis(&mut self, b: &mut dyn Backend, budget: Duration) -> Result<bool, String> {
        if !self.laeuft { return Ok(false); }
        let ende = Instant::now() + budget;
        loop {
            if b.state() == RunState::Running {
                self.fremd = None;
                if Instant::now() >= ende { return Ok(false); }
                std::thread::sleep(Duration::from_micros(200));
                continue;
            }
            match self.halt_pruefen(b)? {
                Some(true) => { self.laeuft = false; self.auftrag_loeschen(b)?; self.lesen(b)?; self.merken(); return Ok(true); }
                Some(false) => b.cont()?,
                None => return Ok(false),
            }
            if Instant::now() >= ende { return Ok(false); }
        }
    }

    /// `Some(true)`: anhalten, `Some(false)`: weiterlaufen, `None`: fremder Halt, erst dem Assembler-Debugger lassen
    fn halt_pruefen(&mut self, b: &mut dyn Backend) -> Result<Option<bool>, String> {
        let hit = b.last_hit();
        if hit == Some(Hit::Exec(self.daten.ende)) && self.bereit() {
            if self.gestartet {
                self.gestartet = false; self.beendet = true; self.stand.beendet = true;
                self.auftrag_loeschen(b)?;
                self.start_setzen(b)?;
            }
            return Ok(Some(false));
        }
        if hit != Some(Hit::Exec(self.daten.anweisung)) || !self.bereit() {
            // Haltepunkt des Assembler-Debuggers: beim ersten Mal ihm überlassen (er prüft Bedingung und Ignorieren), steht es dann noch, ist es ein Halt.
            // Ohne Treffer kann auch nur die Bestätigung des Fortsetzens noch ausstehen (jeder Monitorbefehl hält VICE kurz an): erst nach einer Frist.
            let Some(seit) = self.fremd else { self.fremd = Some(Instant::now()); return Ok(None) };
            return Ok(if hit.is_none() && seit.elapsed() < FREMD_FRIST { None } else { Some(true) });
        }
        let k = self.kopf(b)?;
        // BASIC-ROM ausgeblendet: unter der Adresse läuft etwas anderes
        if k.port & 3 != 3 || (k.curlin >> 8) as u8 == DIREKT { return Ok(Some(false)); }
        if let Some(id) = self.start_cp.take() { b.clear_breakpoint_id(id)?; }
        self.gestartet = true; self.beendet = false; self.stand.beendet = false;
        let erstes = b.read_mem(k.txtptr, 1)?.first().copied().unwrap_or(0);
        if erstes == 0 || erstes == b':' { return Ok(Some(false)); }                  // leere Anweisung
        let nr = k.curlin as u32;
        if self.karte.erzeugt(nr) { self.erzeugtes_ueberspringen(b)?; return Ok(Some(false)); }
        let am_anfang = self.zeilen.iter().any(|z| z.nr == k.curlin && z.erste_anweisung() == k.txtptr);
        if am_anfang && self.punkt_haelt(b, nr, &k) { return Ok(Some(true)); }
        let Some(art) = self.auftrag.as_ref().map(|a| a.art) else { return Ok(Some(false)) };
        let sp = b.registers()?.sp;
        Ok(Some(match art {
            Art::Anweisung | Art::Ueber(None) => true,
            Art::Ueber(Some(grenze)) | Art::Raus(grenze) => sp >= grenze,
            Art::Bis(z) => z == nr && am_anfang,
            Art::Zeile { start, ueber } => {
                if nr != start || am_anfang { true } else {
                    if ueber { self.zeile_ueber_weiter(b, art, k.txtptr, k.curlin, sp)?; }
                    false
                }
            }
        }))
    }

    /// Zeilenweise „Über“, noch in der Startzeile: ruft die Anweisung ein Unterprogramm, erst wieder auf diesem Stack-Stand halten
    fn zeile_ueber_weiter(&mut self, b: &mut dyn Backend, art: Art, ptr: u16, curlin: u16, sp: u8) -> Result<(), String> {
        let ruft = self.zeilen.iter().find(|z| z.nr == curlin).is_some_and(|z| decoder::ruft_unterprogramm(z, ptr, &self.daten.token));
        let bed = if ruft { Some(Bedingung::SpAb(sp)) } else { None };
        if let Some(a) = self.auftrag.take() { b.clear_breakpoint_id(a.cp)?; }
        let cp = b.set_breakpoint_if(self.daten.anweisung, bed.as_ref())?;
        self.auftrag = Some(Auftrag { art, cp, erzeugtes_uebersprungen: false });
        Ok(())
    }

    /// Ein Schritt ist in erzeugte Zeilen geraten (Loader): liegen sie alle am Ende, hält der Schritt erst wieder davor an, statt bei jeder Anweisung
    fn erzeugtes_ueberspringen(&mut self, b: &mut dyn Backend) -> Result<(), String> {
        let (Some(ab), Some(a)) = (self.karte.erzeugt_ab(), self.auftrag.as_ref()) else { return Ok(()) };
        if a.erzeugtes_uebersprungen || !matches!(a.art, Art::Anweisung | Art::Ueber(None)) { return Ok(()); }
        let art = a.art;
        let vorher = Bedingung::wort_unter(self.daten.curlin, ab.min(0xFFFF) as u16);
        self.auftrag_loeschen(b)?;
        let cp = b.set_breakpoint_if(self.daten.anweisung, Some(&vorher))?;
        self.auftrag = Some(Auftrag { art, cp, erzeugtes_uebersprungen: true });
        Ok(())
    }

    fn position_zeile(&self, nr: u32) -> Position {
        let (datei, zeile) = self.karte.quelle(nr).map_or((None, 0), |(f, z)| (Some(f.to_string()), z));
        Position { nr, anweisung: 1, nach_then: 0, datei, zeile, spalte: None }
    }

    fn position(&self, nr: u16, txtptr: u16) -> Position {
        let mut p = self.position_zeile(nr as u32);
        let Some(z) = self.zeilen.iter().find(|z| z.nr == nr) else { return p };
        let Some(s) = decoder::stelle(z, txtptr, &self.daten.token) else { return p };
        p.anweisung = s.anweisung + 1; p.nach_then = s.nach_then;
        let gesamt = decoder::trenner(&z.tokens, &self.daten.token).len() + 1;
        p.spalte = p.datei.as_ref().and_then(|f| self.quellen.get(f)).and_then(|l| l.get(p.zeile.wrapping_sub(1))).and_then(|q| spalte(q, s.anweisung, s.nach_then, gesamt));
        p
    }

    /// Abbild der stehenden Maschine lesen
    pub fn lesen(&mut self, b: &mut dyn Backend) -> Result<(), String> {
        let mut st = Stand { rom: self.rom, beendet: self.beendet, punkte: self.punktliste(), fehler: self.bed_fehler.clone(), zeilenschritt: self.zeilenschritt, ..Default::default() };
        if !self.bereit() { st.ebene = Ebene::Maschine; self.stand = st; return Ok(()); }
        let k = self.kopf(b)?;
        let r = b.registers()?;
        let rom_weg = k.port & 3 != 3;
        st.ebene = if (k.curlin >> 8) as u8 == DIREKT { Ebene::Direkt }
            else if rom_weg || (0x0200..0xA000).contains(&r.pc) || (0xC000..0xD000).contains(&r.pc) { Ebene::Maschine }
            else if r.pc == self.daten.anweisung { Ebene::Anweisung } else { Ebene::Mitten };
        // Programm noch dasselbe wie im Build?
        if !self.text.is_empty() {
            let ab = self.zeilen.first().map_or(0x0801, |z| z.addr);
            st.abweichung = b.read_space("ram", ab, self.text.len())? != self.text;
        }
        if st.ebene != Ebene::Direkt && !st.abweichung {
            st.pos = Some(self.position(k.curlin, k.txtptr));
        } else if st.ebene != Ebene::Direkt {
            st.pos = Some(Position { nr: k.curlin as u32, anweisung: 1, ..Default::default() });
        }
        let w = |a: u16| u16::from_le_bytes([k.zp[a as usize], k.zp[a as usize + 1]]);
        let (vartab, arytab, strend) = (w(self.daten.vartab), w(self.daten.arytab), w(self.daten.strend));
        let plausibel = vartab <= arytab && arytab <= strend && strend <= 0xA000;
        let (skalar, felder) = if plausibel && (st.ebene != Ebene::Direkt || self.gestartet) {
            (lies(b, vartab, (arytab - vartab) as usize)?, lies(b, arytab, (strend - arytab) as usize)?)
        } else { (vec![], vec![]) };
        let skalar = decoder::skalare(&skalar);
        let felder = decoder::felder(&felder);
        let mut namen: HashMap<u16, String> = HashMap::new();       // Adresse des Werts → Name (für FOR)
        for (i, (n, v)) in skalar.iter().enumerate() {
            let (art, wert) = self.wert_text(b, v)?;
            namen.insert(vartab + (i as u16) * 7 + 2, self.langer_name(n, false));
            let (laenge, adresse) = match v { Wert::Text { len, ptr } => (Some(*len), Some(*ptr)), _ => (None, None) };
            st.variablen.push(Variable { name: self.langer_name(n, false), kurz: n.clone(), art, wert, dims: vec![], elemente: vec![], laenge, adresse, geaendert: false });
        }
        for f in &felder {
            let art = if f.name.ends_with('$') { "str" } else if f.name.ends_with('%') { "int" } else { "num" };
            let mut elemente = vec![];
            for (i, v) in f.werte.iter().take(FELD_GRENZE).enumerate() { elemente.push(Element { index: f.indizes(i), wert: self.wert_text(b, v)?.1 }); }
            st.variablen.push(Variable { name: self.langer_name(&f.name, true), kurz: f.name.clone(), art, wert: String::new(), dims: f.dims.clone(), elemente, laenge: None, adresse: None, geaendert: false });
        }
        if st.ebene != Ebene::Direkt && !st.abweichung {
            let seite = b.read_mem(0x100, 0x100)?;
            for r2 in decoder::rahmen(&seite, r.sp, &self.zeilen, &self.daten.token) {
                st.aufruf.push(match r2 {
                    Rahmen::Gosub { zeile, txtptr, .. } => Aufruf { art: "gosub", pos: self.position(zeile, txtptr), variable: None, bis: None, schritt: None, wert: None },
                    Rahmen::For { var, schritt, grenze, zeile, txtptr } => {
                        let wert = st.variablen.iter().find(|v| v.dims.is_empty() && namen.get(&var) == Some(&v.name)).map(|v| v.wert.clone());
                        Aufruf { art: "for", pos: self.position(zeile, txtptr), variable: namen.get(&var).cloned(), bis: Some(decoder::zahl_text(grenze)), schritt: Some(decoder::zahl_text(schritt)), wert }
                    }
                });
            }
        }
        // Änderungen gegenüber dem vorigen Halt
        if let Some(alt) = &self.vorher {
            for v in &mut st.variablen { v.geaendert = alt.get(&schluessel(v)).map_or(true, |a| *a != inhalt(v)); }
        }
        st.verlauf = self.verlauf.iter().map(|(nr, ptr)| self.position(*nr, *ptr)).collect();
        self.stand = st;
        Ok(())
    }

    /// Nach einem angenommenen Halt: Verlauf fortschreiben und die Werte für den Vergleich beim nächsten Halt merken
    fn merken(&mut self) {
        self.vorher = Some(self.stand.variablen.iter().map(|v| (schluessel(v), inhalt(v))).collect());
        if let (Some(p), Ebene::Anweisung) = (&self.stand.pos, self.stand.ebene) {
            let ptr = self.zeilen.iter().find(|z| z.nr as u32 == p.nr).map(|z| {
                let tr = decoder::trenner(&z.tokens, &self.daten.token);
                z.text_ab() + if p.anweisung <= 1 { 0 } else { tr.get(p.anweisung - 2).map_or(0, |i| *i as u16 + 1) }
            });
            if let Some(ptr) = ptr { self.verlauf.push((p.nr as u16, ptr)); }
            if self.verlauf.len() > VERLAUF_GRENZE { self.verlauf.remove(0); }
            self.stand.verlauf = self.verlauf.iter().map(|(nr, ptr)| self.position(*nr, *ptr)).collect();
        }
    }

    fn langer_name(&self, kurz: &str, feld: bool) -> String {
        self.karte.namen.iter().find(|(_, k, f)| *f == feld && k.eq_ignore_ascii_case(kurz)).map_or_else(|| kurz.to_string(), |n| n.0.clone())
    }

    fn wert_text(&self, b: &mut dyn Backend, v: &Wert) -> Result<(&'static str, String), String> {
        Ok(match v {
            Wert::Zahl(x) => ("num", decoder::zahl_text(*x)),
            Wert::Ganz(x) => ("int", x.to_string()),
            Wert::Funktion => ("fn", String::new()),
            Wert::Text { len, ptr } => {
                let bytes = lies(b, *ptr, *len as usize)?;
                ("str", format!("\"{}\"", bytes.iter().map(|c| gross(vc_basic::petscii::to_text(*c, &self.dialekt))).collect::<String>()))
            }
        })
    }
}

/// Text eines PETSCII-Zeichens in der Schreibweise des Geräts (Großschrift); Steuerzeichen `{name}` bleiben
fn gross(t: String) -> String { if t.starts_with('{') { t } else { t.to_ascii_uppercase() } }

fn lies(b: &mut dyn Backend, a: u16, n: usize) -> Result<Vec<u8>, String> {
    let n = n.min(0x10000 - a as usize);
    if n == 0 { return Ok(vec![]); }
    b.read_space("ram", a, n)
}

/// Werte für die Bedingungen, beim Halt aus dem Speicher der Maschine gelesen (Variablen erst, wenn eine gebraucht wird)
struct Werte<'a> {
    b: &'a mut dyn Backend,
    daten: &'a Daten,
    zp: &'a [u8],
    skalare: Option<Vec<(String, Wert)>>,
    felder: Option<Vec<decoder::Feld>>,
}

impl Werte<'_> {
    fn zeiger(&self, a: u16) -> u16 { u16::from_le_bytes([self.zp[a as usize], self.zp[a as usize + 1]]) }
    fn bereich(&mut self, von: u16, bis: u16) -> Result<Vec<u8>, String> {
        let (von, bis) = (self.zeiger(von), self.zeiger(bis));
        if von > bis || bis > 0xA000 { return Ok(vec![]); }
        lies(self.b, von, (bis - von) as usize)
    }
    fn atom(&mut self, w: &Wert) -> Result<Atom, String> {
        Ok(match w {
            Wert::Zahl(x) => Atom::Zahl(*x),
            Wert::Ganz(x) => Atom::Zahl(*x as f64),
            Wert::Text { len, ptr } => Atom::Text(lies(self.b, *ptr, *len as usize)?),
            Wert::Funktion => Atom::Zahl(0.0),
        })
    }
    fn alle_felder(&mut self) -> Result<&[decoder::Feld], String> {
        if self.felder.is_none() { let bytes = self.bereich(self.daten.arytab, self.daten.strend)?; self.felder = Some(decoder::felder(&bytes)); }
        Ok(self.felder.as_deref().unwrap_or_default())
    }
}

impl Speicher for Werte<'_> {
    fn skalar(&mut self, name: &str) -> Result<Option<Atom>, String> {
        if self.skalare.is_none() { let bytes = self.bereich(self.daten.vartab, self.daten.arytab)?; self.skalare = Some(decoder::skalare(&bytes)); }
        let w = self.skalare.as_ref().and_then(|v| v.iter().find(|(n, _)| n == name)).map(|(_, w)| w.clone());
        w.map(|w| self.atom(&w)).transpose()
    }
    fn feld(&mut self, name: &str) -> Result<Option<Vec<usize>>, String> { Ok(self.alle_felder()?.iter().find(|f| f.name == name).map(|f| f.dims.clone())) }
    fn element(&mut self, name: &str, nummer: usize) -> Result<Atom, String> {
        let w = self.alle_felder()?.iter().find(|f| f.name == name).and_then(|f| f.werte.get(nummer)).cloned().ok_or_else(|| vc_i18n::t!("basicdbg-bed-index", name = format!("{name}(…)")))?;
        self.atom(&w)
    }
    fn peek(&mut self, adresse: u16) -> Result<u8, String> { Ok(self.b.read_mem(adresse, 1)?.first().copied().unwrap_or(0)) }
}

fn schluessel(v: &Variable) -> String { format!("{}{}", v.kurz, if v.dims.is_empty() { "" } else { "(" }) }
fn inhalt(v: &Variable) -> String { if v.dims.is_empty() { v.wert.clone() } else { v.elemente.iter().map(|e| e.wert.as_str()).collect::<Vec<_>>().join("\u{1}") } }

/// Passt die Datei zum ROM der Maschine? Bekannte Prüfsumme: bestätigt; sonst passende Signatur am Haltepunkt-Ort: unbestätigt
fn erkennen(b: &mut dyn Backend, daten: &[Daten], pruefen: bool) -> Option<(Daten, &'static str)> {
    if !pruefen { return daten.first().map(|d| (d.clone(), "bestaetigt")); }
    for d in daten {
        if b.read_space("rom", d.rom_base, d.rom_len).is_ok_and(|r| vc_roms::hash::crc32(&r) == d.crc32) { return Some((d.clone(), "bestaetigt")); }
    }
    daten.iter().find(|d| b.read_mem(d.signatur.addr, d.signatur.len).is_ok_and(|r| vc_roms::hash::crc32(&r) == d.signatur.crc32)).map(|d| (d.clone(), "unbestaetigt"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::basicdbg::daten::tests::c64;
    use vc_emu::basicfake::BasicFake;

    const Q: &str = "10 GOSUB 100:B=1\n20 C=2:GOSUB 100\n30 END\n100 D=1\n110 RETURN\n";

    fn data() -> std::path::PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data") }

    /// Programm übersetzen, Attrappe mit zwei Variablen (`A`=1, `B$`="HI") und Sitzung darauf
    fn sitzung(q: &str) -> (BasicFake, BasicDebug) {
        let d = vc_basic::Dialect::load(&data(), "cbm_v2").unwrap();
        let r = vc_basic::compile_plain_cbm(q, &d, &vc_basic::PlainOptions::new("a.bas", 63999), 0x0801).unwrap();
        let karte = Karte::neu(&r.zeilen, &(1..=q.lines().count()).map(|n| vc_basic::SourceLine::new("a.bas", n)).collect::<Vec<_>>(), &[], "a.bas", Path::new(""), &r.names);
        // A = 1; B$ = 2 Zeichen ab $9000
        let vars = [b'A', 0, 0x81, 0, 0, 0, 0, b'B', 0x80, 2, 0x00, 0x90, 0, 0];
        let mut fake = BasicFake::neu(&r.prg, &vars);
        fake.write_mem(0x9000, &[0x48, 0x49]).unwrap();
        let quellen = HashMap::from([("a.bas".to_string(), q.lines().map(String::from).collect())]);
        let s = BasicDebug::neu(&mut fake, vec![c64()], karte, &r.prg, quellen, &data(), false).unwrap();
        (fake, s)
    }

    fn halt(s: &mut BasicDebug, b: &mut BasicFake) -> Stand {
        assert!(s.bearbeiten(b, Duration::from_millis(500)).unwrap(), "kein Halt");
        s.stand().clone()
    }
    fn ort(st: &Stand) -> (u32, usize) { let p = st.pos.as_ref().expect("Position"); (p.nr, p.anweisung) }

    #[test]
    fn zeilenhaltepunkt_aufrufkette_variablen_und_raus() {
        let (mut b, mut s) = sitzung(Q);
        s.haltepunkt(&mut b, 100, true).unwrap();
        assert!(s.haltepunkt(&mut b, 55, true).is_err(), "Zeile 55 gibt es nicht");
        s.weiter(&mut b).unwrap();
        let st = halt(&mut s, &mut b);
        assert_eq!((st.ebene, ort(&st)), (Ebene::Anweisung, (100, 1)));
        let a = &st.aufruf[0];
        assert_eq!((a.art, a.pos.nr, a.pos.anweisung), ("gosub", 10, 1));
        assert_eq!(a.pos.datei.as_deref(), Some("a.bas"));
        let v: Vec<(&str, &str, &str)> = st.variablen.iter().map(|v| (v.name.as_str(), v.art, v.wert.as_str())).collect();
        assert_eq!(v, vec![("A", "num", "1"), ("B$", "str", "\"HI\"")]);
        assert_eq!(st.pos.as_ref().unwrap().spalte, Some((4, 7)), "`D=1` in „100 D=1“");
        s.raus(&mut b).unwrap();
        let st = halt(&mut s, &mut b);
        assert_eq!((ort(&st), st.aufruf.len()), ((10, 2), 0));
        assert!(s.raus(&mut b).is_err(), "nicht in einem Unterprogramm");
    }

    #[test]
    fn schritt_hinein_und_ueber() {
        let (mut b, mut s) = sitzung(Q);
        s.haltepunkt(&mut b, 10, true).unwrap();
        s.weiter(&mut b).unwrap();
        assert_eq!(ort(&halt(&mut s, &mut b)), (10, 1));
        s.ueber(&mut b).unwrap();
        assert_eq!(ort(&halt(&mut s, &mut b)), (10, 2), "GOSUB als Ganzes");
        s.hinein(&mut b).unwrap();
        assert_eq!(ort(&halt(&mut s, &mut b)), (20, 1));
        s.hinein(&mut b).unwrap();
        assert_eq!(ort(&halt(&mut s, &mut b)), (20, 2));
        s.hinein(&mut b).unwrap();
        let st = halt(&mut s, &mut b);
        assert_eq!(ort(&st), (100, 1), "hinein geht in das Unterprogramm");
        assert_eq!(st.verlauf.iter().map(|p| p.nr).collect::<Vec<_>>(), vec![10, 10, 20, 20, 100]);
    }

    #[test]
    fn zeilenweise_ueber_und_hinein() {
        let (mut b, mut s) = sitzung(Q);
        s.haltepunkt(&mut b, 10, true).unwrap();
        s.weiter(&mut b).unwrap();
        halt(&mut s, &mut b);
        s.zeilenschritt_setzen(true);
        s.ueber(&mut b).unwrap();
        assert_eq!(ort(&halt(&mut s, &mut b)), (20, 1), "nächste Zeile trotz GOSUB in der Zeile");
        s.ueber(&mut b).unwrap();
        assert_eq!(ort(&halt(&mut s, &mut b)), (30, 1), "das GOSUB am Zeilenende wird übersprungen");
    }

    #[test]
    fn ende_und_bis_zeile() {
        let (mut b, mut s) = sitzung(Q);
        s.bis_zeile(&mut b, 30).unwrap();
        let st = halt(&mut s, &mut b);
        assert_eq!(ort(&st), (30, 1));
        assert!(!st.beendet);
        s.weiter(&mut b).unwrap();
        assert!(!s.bearbeiten(&mut b, Duration::from_millis(50)).unwrap());
        assert!(s.stand().beendet);
    }

    #[test]
    fn geaenderte_werte_und_abweichendes_programm() {
        let (mut b, mut s) = sitzung(Q);
        s.haltepunkt(&mut b, 10, true).unwrap();
        s.haltepunkt(&mut b, 20, true).unwrap();
        s.weiter(&mut b).unwrap();
        assert!(halt(&mut s, &mut b).variablen.iter().all(|v| !v.geaendert), "beim ersten Halt ist nichts „geändert“");
        let vartab = u16::from_le_bytes([b.read_mem(0x2D, 1).unwrap()[0], b.read_mem(0x2E, 1).unwrap()[0]]);
        b.write_mem(vartab + 2, &[0x82]).unwrap();      // A = 2
        b.write_mem(0x080C, b"9").unwrap();             // Programmtext verändert (`B=1` → `B=9`)
        s.weiter(&mut b).unwrap();
        let st = halt(&mut s, &mut b);
        assert_eq!(st.variablen.iter().map(|v| v.geaendert).collect::<Vec<_>>(), vec![true, false]);
        assert!(st.abweichung);
        assert!(st.pos.unwrap().datei.is_none(), "ohne Quellzeile, wenn das Programm abweicht");
    }

    #[test]
    fn erzeugte_zeilen_halten_nicht() {
        let q = "10 GOSUB 100\n20 END\n100 A=1:RETURN\n";
        let (mut b, mut s) = sitzung(q);
        s.karte.zeilen.get_mut(&100).unwrap().erzeugt = true;
        assert!(!s.haltbar(100));
        s.haltepunkt(&mut b, 10, true).unwrap();
        s.weiter(&mut b).unwrap();
        halt(&mut s, &mut b);
        s.hinein(&mut b).unwrap();
        assert_eq!(ort(&halt(&mut s, &mut b)), (20, 1), "der Loader läuft durch");
    }

    fn bed(s: &BasicDebug, b: &mut BasicFake, text: &str, q: &str) -> Ausdruck {
        let _ = (s, b);
        let d = vc_basic::Dialect::load(&data(), "cbm_v2").unwrap();
        let r = vc_basic::compile_plain_cbm(q, &d, &vc_basic::PlainOptions::new("a.bas", 63999), 0x0801).unwrap();
        let namen = crate::basicdbg::Namen::neu(&decoder::zeilen(&r.prg), &[], c64().token.rem, c64().token.data);
        Ausdruck::lesen(text, &namen).unwrap()
    }
    /// Schleife über Zeile 100; `A` = 1 und `B$` = "HI" stehen in der Attrappe
    const SCHLEIFE: &str = "10 GOSUB 100\n20 GOTO 10\n100 A=A:B$=B$:RETURN\n";

    #[test]
    fn bedingung_und_ignorier_zaehler() {
        let (mut b, mut s) = sitzung(SCHLEIFE);
        let falsch = bed(&s, &mut b, "a=2", SCHLEIFE);
        s.punkt_setzen(&mut b, 100, Some(falsch), 0).unwrap();
        s.weiter(&mut b).unwrap();
        assert!(!s.bearbeiten(&mut b, Duration::from_millis(50)).unwrap(), "falsche Bedingung hält nicht");
        s.pause(&mut b).unwrap();
        let wahr = bed(&s, &mut b, "a=1 and b$=\"hi\"", SCHLEIFE);
        s.punkt_setzen(&mut b, 100, Some(wahr), 3).unwrap();
        s.weiter(&mut b).unwrap();
        let st = halt(&mut s, &mut b);
        assert_eq!((ort(&st), st.fehler.clone()), ((100, 1), None));
        let p = &st.punkte[0];
        assert_eq!((p.cond.as_deref(), p.ignore, p.hits), (Some("a=1 and b$=\"hi\""), 3, 4), "dreimal vorbei, beim vierten Durchlauf halten");
        s.weiter(&mut b).unwrap();
        assert_eq!(halt(&mut s, &mut b).punkte[0].hits, 5);
        // Bedingung entfernen: nur noch der Zähler
        s.punkt_setzen(&mut b, 100, None, 0).unwrap();
        assert_eq!((s.stand().punkte.len(), s.stand().punkte[0].cond.clone()), (1, None));
    }

    #[test]
    fn fehler_in_der_bedingung_haelt_an_und_wird_genannt() {
        let (mut b, mut s) = sitzung(SCHLEIFE);
        let a = bed(&s, &mut b, "1/(a-1)", SCHLEIFE);
        s.punkt_setzen(&mut b, 100, Some(a), 0).unwrap();
        s.weiter(&mut b).unwrap();
        let st = halt(&mut s, &mut b);
        let f = st.fehler.expect("Fehler");
        assert!(f.contains("100") && f.contains("Division"), "{f}");
        s.hinein(&mut b).unwrap();
        assert_eq!(halt(&mut s, &mut b).fehler, None, "beim nächsten Halt ist der Fehler weg");
    }

    #[test]
    fn unbekanntes_rom_nur_maschinenebene() {
        let (mut b, _) = sitzung(Q);
        let s = BasicDebug::neu(&mut b, vec![c64()], Karte::default(), &[1, 8, 0, 0], HashMap::new(), &data(), true).unwrap();
        assert_eq!(s.stand().rom, "unbekannt");
        assert!(!s.bereit());
    }
}
