// SPDX-License-Identifier: GPL-3.0-or-later
//! DATA-Loader (Konzept „DATA-Zeilen samt Loader aus allen Editoren“, Schritte S2/S3; Messungen: `docs/data-loader-s1.md`):
//! `#include "graphics/hero.vcsprite" loader [at=$3000] [noactivate]`.
//!
//! Der Kern hier liest keine Dateien und kennt keine Medienformate: Der Aufrufer liefert je Medium Bytes und Farben ([`Source`]) und die
//! Zahlen des Systems ([`SystemData`], `data/basic/loader/<system>.json`). Er wählt den Speicherplatz ([`plan`]), erzeugt den BASIC-Text
//! ([`generate`]) und prüft nach dem Übersetzen das Programmende ([`finish`]).
//!
//! Zwei Formen des erzeugten Textes ([`Mode`]):
//! * **Build** (`#include … loader`): Der Build hängt `END`, die Loader und ihre `DATA`-Zeilen als **zusammenhängenden Block** ans Programmende
//!   (in der [`LineMap`](crate::LineMap) als erzeugt mit der `#include`-Stelle gekennzeichnet). BASIC V2 kennt kein `RESTORE zeile`; der Build
//!   setzt deshalb den DATA-Zeiger `$41/$42` selbst auf das Nullbyte vor der ersten DATA-Zeile des Loaders (die Adresse kennt erst der Build,
//!   [`finish`] trägt sie ein).
//! * **Copy** (in den Quelltext kopierter Text, kann geändert werden): Der Loader sucht seine DATA über eine Marke als Zeichenkette.
//!
//! Je System ein [`Style`] (wie aktiviert und geschützt wird) und seine Zahlen in `data/basic/loader/<system>.json`; Speicherausbau und Dialekt
//! überschreiben einzelne Werte (`memory`, `dialectOverrides`). Nur Systeme, deren Weg im Emulator geprüft ist, haben eine Datei; alles andere
//! meldet der Build mit Grund (`B198`). Außer BASIC V2 kennen alle Dialekte `RESTORE zeile`: dort braucht der Loader keinen Zeiger-Trick.
use crate::plain::{include_directive, LineMap, PlainOptions, SourceLine};
use std::path::Path;
use vc_core::{msg, Diagnostic};

/// Zusätze hinter `#include "pfad" loader`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options { pub at: Option<u16>, pub activate: bool }

impl Default for Options { fn default() -> Self { Options { at: None, activate: true } } }

/// Ergebnis von [`parse_directive`]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Tail {
    /// kein Loader (auch bei anderem Text hinter dem Pfad, wie bisher)
    Plain,
    Loader(Options),
    /// ein Loader-Zusatz, der nicht verstanden wird (Text hinter dem Pfad)
    Bad(String),
}

/// Zusätze einer Zeile `#include "pfad" …`
pub fn parse_directive(line: &str) -> Tail {
    let Some(path) = include_directive(line) else { return Tail::Plain };
    let t = line.trim();
    let Some(p) = t.find('"') else { return Tail::Plain };
    let tail = t[p + 1 + path.len()..].strip_prefix('"').unwrap_or("").trim();
    let tail = tail.split(';').next().unwrap_or("").trim();
    let mut words = tail.split_whitespace();
    let Some(first) = words.next() else { return Tail::Plain };
    if !first.eq_ignore_ascii_case("loader") {
        let f = first.to_ascii_lowercase();
        return if f == "noactivate" || f.starts_with("at=") { Tail::Bad(tail.to_string()) } else { Tail::Plain };
    }
    let mut o = Options::default();
    for w in words {
        let l = w.to_ascii_lowercase();
        if l == "noactivate" && o.activate { o.activate = false; }
        else if let Some(a) = l.strip_prefix("at=").filter(|_| o.at.is_none()).and_then(parse_addr) { o.at = Some(a); }
        else { return Tail::Bad(tail.to_string()); }
    }
    Tail::Loader(o)
}

/// Sieht der Pfad nach einem Medium aus (`hero.vcsprite`, alt `.asset.json`)? Die genaue Prüfung macht der Lieferant.
pub fn is_media_name(path: &str) -> bool {
    let p = path.to_ascii_lowercase();
    p.ends_with(".asset.json") || p.rsplit('/').next().and_then(|n| n.rsplit_once('.')).map_or(false, |(_, e)| e.starts_with("vc") && e != "vcprj")
}

/// Adresse in `$C000`, `0xC000` oder dezimaler Schreibweise
pub fn parse_addr(s: &str) -> Option<u16> {
    let s = s.trim();
    if let Some(h) = s.strip_prefix('$').or_else(|| s.strip_prefix("0x")).or_else(|| s.strip_prefix("0X")) { return u16::from_str_radix(h, 16).ok(); }
    s.parse().ok()
}

/// Was der Aufrufer zu einem Medium liefert
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Source {
    /// Name des Mediums (wird zu `load_<name>` und `show_<name>`)
    pub name: String,
    pub content: Content,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Content {
    /// Bilder hintereinander, je 64 Byte; Farben und Modus des ersten Bildes
    Sprite { frames: Vec<u8>, multicolor: bool, color: u8, mc1: u8, mc2: u8 },
    /// Zeichensatz (8 Byte je Zeichen)
    Charset { bytes: Vec<u8>, multicolor: bool, mc1: u8, mc2: u8, fg: u8, bg: u8 },
    /// Zeichen und Farben (`attrs` leer: das System speichert keine Farbe je Zeichen im Medium)
    Screen { chars: Vec<u8>, attrs: Vec<u8>, border: u8, background: u8, fg: u8 },
    /// Atari Player/Missile: je Player die Zeilen der Grafik (ohne Auffüllbytes)
    Pmg { players: Vec<Vec<u8>>, colors: [u8; 4], sizes: [u8; 4], prior: u8 },
    /// MEGA65-Palette: 256 × Rot, 256 × Grün, 256 × Blau in Registerform
    Palette { rgb: Vec<u8> },
    /// Kacheln und Karte: der zusammengeführte Zeichensatz und ein fertiger Bildschirm daraus (Konzept, Entscheidung 5). Ein Loader lädt beides
    /// und zeigt den Bildschirm mit dem Zeichensatz; `at=` gilt für den Zeichensatz, der Bildschirm liegt fest (oder im Puffer bei `noactivate`).
    Tiles { bytes: Vec<u8>, multicolor: bool, mc1: u8, mc2: u8, chars: Vec<u8>, attrs: Vec<u8>, border: u8, background: u8, fg: u8 },
    /// C64-Tracker-Lied (SID): Spielroutine und Tabellen als Maschinencode; der Planer übersetzt ihn für den gewählten Platz
    Song { asm: SongAsm },
    /// BASIC-65-Lied (`PLAY`): Anweisungen ohne Zeilennummern, kein DATA; `setup` (`VOL`, `TEMPO`, `ENVELOPE`) läuft beim Laden, `play` beim Aktivieren
    Play { setup: Vec<String>, play: Vec<String> },
}

/// Spielroutine samt Liedtabellen: der Aufrufer (der den Assembler kennt) übersetzt sie für den Platz, den der Planer wählt.
/// `size` gilt für jeden Platz (die Länge hängt nicht von der Adresse ab); `key` unterscheidet Lieder beim Vergleich.
#[derive(Clone)]
pub struct SongAsm { pub assemble: std::sync::Arc<dyn Fn(usize) -> Result<Vec<u8>, String> + Send + Sync>, pub size: usize, pub key: String }

impl std::fmt::Debug for SongAsm { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "SongAsm({} Byte)", self.size) } }
impl PartialEq for SongAsm { fn eq(&self, o: &Self) -> bool { self.key == o.key && self.size == o.size } }
impl Eq for SongAsm {}
impl SongAsm {
    /// Platzhalter für ein System ohne Loader für Lieder (der Planer meldet den Grund)
    pub fn empty() -> SongAsm { SongAsm { assemble: std::sync::Arc::new(|_| Err(String::new())), size: 0, key: String::new() } }
}

impl Content {
    /// Kennung der Art (`sprite`, `charset`, `screen`, `pmg`, `palette`, `tiles`)
    pub fn kind(&self) -> &'static str { match self { Content::Sprite { .. } => "sprite", Content::Charset { .. } => "charset", Content::Screen { .. } => "screen", Content::Pmg { .. } => "pmg", Content::Palette { .. } => "palette", Content::Tiles { .. } => "tiles", Content::Song { .. } => "song", Content::Play { .. } => "play" } }

    /// Der Zeichensatz und der Bildschirm einer Kachelkarte als einzelne Inhalte (`None` bei anderen Arten)
    fn split_tiles(&self) -> Option<(Content, Content)> {
        let Content::Tiles { bytes, multicolor, mc1, mc2, chars, attrs, border, background, fg } = self else { return None };
        Some((Content::Charset { bytes: bytes.clone(), multicolor: *multicolor, mc1: *mc1, mc2: *mc2, fg: *fg, bg: *background },
              Content::Screen { chars: chars.clone(), attrs: attrs.clone(), border: *border, background: *background, fg: *fg }))
    }
}

/// Ein Medium, das mit `loader` eingebunden ist
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Use {
    /// Pfad wie in der Zeile (mit dem Ordner der einbindenden Datei)
    pub path: String,
    pub options: Options,
    pub source: Source,
}

/// Wie ein System aktiviert und adressiert
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style { C64, Vic20, C128, Ted, Mega65, Atari }

/// Wie der Speicher der Daten vor BASIC geschützt wird
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Protect {
    /// BASIC-Obergrenze senken (`$37/$38`, `$33/$34`)
    Top,
    /// Grafikbereich reservieren (`GRAPHIC 1`): BASIC-Programm wandert darüber
    Graphic,
    /// Atari: `RAMTOP` senken und `GRAPHICS 0`
    Ramtop,
    /// MEGA65: `MEM` hält Bänke 4/5 frei
    Mem,
}

/// Zahlen eines Systems (`data/basic/loader/<system>.json`)
#[derive(Debug, Clone)]
pub struct SystemData {
    pub style: Style,
    pub dialects: Vec<String>,
    /// Arten von Medien, die der Loader hier lädt
    pub kinds: Vec<String>,
    /// Anfang des BASIC-Programms, wenn er nicht aus dem Ziel kommt (Atari: `MEMLO`)
    pub basic_start: usize,
    pub basic_top: usize,
    /// vom Grafikchip sichtbarer Bereich für Daten (Anfang, Ende ausschließlich)
    pub window: (usize, usize),
    pub holes: Vec<(usize, usize)>,
    /// freies RAM, das ohne Schutz benutzt werden darf (C64 Kassettenpuffer, C128 Sprite-Bereich)
    pub cassette: (usize, usize),
    pub charsets: Vec<usize>,
    /// so viele Zeichen lädt der Loader höchstens (VC-20: 64)
    pub charset_chars: usize,
    /// so viele Zeichen hat ein Zeichensatz-Medium (Atari: 128)
    pub charset_count: usize,
    pub screen: usize,
    pub color_ram: usize,
    /// Spalten und Zeilen des Textbildschirms
    pub screen_size: (usize, usize),
    pub pointers: usize,
    /// Puffer für `noactivate` (freies RAM ohne Schutz); leer: geschützt unterhalb der Obergrenze
    pub buffers: (usize, usize),
    /// freies RAM, in das `at=` bei `noactivate` zeigen darf
    pub ram_at: Vec<(usize, usize)>,
    pub protect: Protect,
    /// Bereich, in dem Daten einen Schutz brauchen
    pub protect_range: (usize, usize),
    /// neuer Anfang des Programms nach der Grafik-Reservierung
    pub relocated: usize,
    /// Ladezeit je Byte in Mikrosekunden (gemessen)
    pub us_per_byte: u32,
}

impl SystemData {
    /// `None`: für das System gibt es noch keine geprüften Zahlen. `memory`: Speicherausbau, `dialect`: BASIC-Dialekt (beide überschreiben Werte)
    pub fn load(data_dir: &Path, system: &str, memory: Option<&str>, dialect: Option<&str>) -> Result<Option<SystemData>, String> {
        if system.is_empty() || !system.chars().all(|c| c.is_ascii_alphanumeric()) { return Ok(None); }
        let p = data_dir.join("basic/loader").join(format!("{system}.json"));
        let t = match vc_core::read_static(&p) { Ok(t) => t, Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None), Err(e) => return Err(format!("{}: {e}", p.display())) };
        let mut v: serde_json::Value = serde_json::from_str(&t).map_err(|e| format!("{}: {e}", p.display()))?;
        for (table, key) in [("memory", memory), ("dialectOverrides", dialect)] {
            if let Some(over) = key.and_then(|k| v[table][k].as_object().cloned()) { for (k, x) in over { v[k.as_str()] = x; } }
        }
        let bad = |k: &str| format!("{}: {k}", p.display());
        let num = |k: &str| v[k].as_u64().map(|x| x as usize).ok_or_else(|| bad(k));
        let opt = |k: &str, d: usize| v[k].as_u64().map_or(d, |x| x as usize);
        let pair = |x: &serde_json::Value| Some((x[0].as_u64()? as usize, x[1].as_u64()? as usize));
        let one = |k: &str| pair(&v[k]).unwrap_or((0, 0));
        let pairs = |k: &str| v[k].as_array().map(|a| a.iter().filter_map(pair).collect::<Vec<_>>()).unwrap_or_default();
        let strings = |k: &str| v[k].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect::<Vec<_>>()).unwrap_or_default();
        let style = match v["style"].as_str() { Some("c64") => Style::C64, Some("vic20") => Style::Vic20, Some("c128") => Style::C128, Some("ted") => Style::Ted, Some("mega65") => Style::Mega65, Some("atari") => Style::Atari, _ => return Err(bad("style")) };
        let protect = match v["protect"].as_str() { Some("top") => Protect::Top, Some("graphic") => Protect::Graphic, Some("ramtop") => Protect::Ramtop, Some("mem") => Protect::Mem, _ => return Err(bad("protect")) };
        let window = pair(&v["graphicsWindow"]).ok_or_else(|| bad("graphicsWindow"))?;
        let basic_top = num("basicTop")?;
        Ok(Some(SystemData {
            style, protect, window, basic_top, dialects: strings("dialects"), kinds: strings("kinds"), basic_start: opt("basicStart", 0), holes: pairs("graphicsHoles"), cassette: one("cassette"),
            charsets: v["charsets"].as_array().map(|a| a.iter().filter_map(|x| x.as_u64().map(|n| n as usize)).collect()).unwrap_or_default(),
            charset_chars: opt("charsetChars", 256), charset_count: opt("charsetCount", 256), screen: opt("screen", 0), color_ram: opt("colorRam", 0),
            screen_size: pair(&v["screenSize"]).unwrap_or((40, 25)), pointers: opt("spritePointers", 0), buffers: one("buffers"), ram_at: pairs("ramAt"),
            protect_range: pair(&v["protectRange"]).unwrap_or((window.0, basic_top)), relocated: opt("relocated", 0), us_per_byte: num("readUsPerByte")? as u32,
        }))
    }
}

/// Speicherlage, die der Aufrufer zum Zielsystem kennt
#[derive(Debug, Clone, Copy, Default)]
pub struct Machine<'a> {
    /// Kennung des Zielsystems (`c64`, `vic20` …)
    pub system: &'a str,
    pub dialect: &'a str,
    /// VC-20 mit 8 KB Erweiterung oder mehr
    pub vic20_expanded: bool,
}

/// Warum es für dieses System keinen Loader gibt (Katalogschlüssel der Meldung `B198`), `None`: es geht
pub fn unavailable(m: &Machine, data: Option<&SystemData>, kind: Option<&str>) -> Option<Unavailable> {
    if m.system == "vic20" && m.vic20_expanded && matches!(kind, Some("charset" | "tiles")) { return Some(Unavailable::Vic20Charset); }
    let Some(d) = data else { return Some(Unavailable::System) };
    if !d.dialects.iter().any(|x| x == m.dialect) { return Some(Unavailable::Dialect); }
    // Kacheln brauchen beides: Zeichensatz und Bildschirm
    let has = |k: &str| d.kinds.iter().any(|x| x == k);
    if kind.map_or(false, |k| if k == "tiles" { !(has("charset") && has("screen")) } else { !has(k) }) { return Some(Unavailable::Kind); }
    None
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unavailable {
    System,
    Dialect,
    /// Art von Medium, die auf diesem System nicht geladen wird
    Kind,
    /// VC-20 ab 8 KB: ein eigener Zeichensatz ließe BASIC nur rund 2,4 KB (gemessen)
    Vic20Charset,
}

/// Block im Speicher, den ein Loader beschreibt (bei [`Item::screen_relative`] ab dem Anfang des Bildschirms)
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block { pub addr: usize, pub bytes: Vec<u8>, /** Atari: ab dem Anfang des Bildschirms (`ZS`) gerechnet */ pub relative: bool }

/// Plan eines Mediums
#[derive(Debug, Clone)]
pub struct Item {
    /// Name ohne `load_`
    pub name: String,
    pub kind: &'static str,
    pub path: String,
    pub activate: bool,
    pub blocks: Vec<Block>,
    /// Atari: der Bildschirm liegt erst zur Laufzeit fest (`SAVMSC`), die Blöcke mit [`Block::relative`] zählen ab dort
    pub screen_relative: bool,
    /// Bereiche, die vor dem Anzeigen auf 0 gesetzt werden (Adresse, Länge)
    pub clear: Vec<(usize, usize)>,
    /// Zeilen vor dem Laden
    pub before: Vec<String>,
    /// Zeilen, die die Daten aktivieren (`@show_<name>`); leer: das Medium lässt sich von dort aus nicht anzeigen
    pub show: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct Plan {
    pub items: Vec<Item>,
    pub style: Style,
    /// Untergrenze des geschützten Bereichs; `None`: kein Schutz nötig
    pub protect: Option<usize>,
    /// Zeile am Anfang jedes Loaders, die den Schutz setzt
    pub protect_line: Option<String>,
    /// Art des Schutzes als kurzer Text (`GRAPHIC`, `MEM 0,1`), leer bei einer Adresse
    pub protect_note: String,
    /// so viele Zeichen eines Zeichensatzes werden höchstens geladen, wenn es weniger sind als im Medium
    pub charset_cut: Option<usize>,
    /// Ladezeit aller Loader in Millisekunden (Schätzung aus der Messung)
    pub load_ms: u32,
}

impl Default for Plan { fn default() -> Self { Plan { items: vec![], style: Style::C64, protect: None, protect_line: None, protect_note: String::new(), charset_cut: None, load_ms: 0 } } }

/// Fehler des Planers (Zeile in der Quelle nennt der Aufrufer)
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanError {
    NameTwice { name: String },
    Address { name: String, addr: u16 },
    ScreenAt { name: String },
    NoSpace { name: String, bytes: usize },
    TooManySprites,
    TooManyPmg,
    /// das Lied lässt sich für den gewählten Platz nicht übersetzen
    Song { name: String, reason: String },
}

fn overlaps(a: (usize, usize), b: (usize, usize)) -> bool { a.0 < b.1 && b.0 < a.1 }

/// Palettenregister des MEGA65 (Rot, Grün, Blau je 256 Byte hintereinander)
const MEGA65_PALETTE: usize = 0xFFD3100;
/// Farb-RAM des MEGA65 (voller Adressraum)
const MEGA65_COLOR: usize = 0xFF80000;
/// Daten, die BASIC für Sprite `n` des MEGA65 benutzt (`$0600`, geprüft in Xemu: Zeigerliste 24 bis 31)
const MEGA65_SPRITES: usize = 0x600;

struct Space<'a> { d: &'a SystemData, used: Vec<(usize, usize)> }

impl Space<'_> {
    /// frei und vom Grafikchip sichtbar (Fenster ohne Löcher)
    fn visible(&self, a: usize, len: usize) -> bool { a >= self.d.window.0 && a + len <= self.d.window.1 && !self.d.holes.iter().any(|h| overlaps((a, a + len), *h)) }
    fn free(&self, a: usize, len: usize) -> bool { !self.used.iter().any(|u| overlaps((a, a + len), *u)) }
    fn in_cassette(&self, a: usize, len: usize) -> bool { a >= self.d.cassette.0 && a + len <= self.d.cassette.1 }
    fn take(&mut self, a: usize, len: usize) { self.used.push((a, a + len)); }
    /// höchste freie sichtbare Stelle mit Ausrichtung `align`
    fn top_down(&mut self, len: usize, align: usize) -> Option<usize> {
        let mut a = self.d.window.1.checked_sub(len)? / align * align;
        loop {
            if a < self.d.window.0 { return None; }
            if self.visible(a, len) && self.free(a, len) { self.take(a, len); return Some(a); }
            a = a.checked_sub(align)?;
        }
    }
    /// freie Sprite-Blöcke im Bereich ohne Schutz
    fn cassette(&mut self, len: usize) -> Option<usize> {
        let mut a = (self.d.cassette.0 + 63) / 64 * 64;
        while a + len <= self.d.cassette.1 {
            if self.free(a, len) { self.take(a, len); return Some(a); }
            a += 64;
        }
        None
    }
    /// Puffer für `noactivate`: freies RAM, sonst geschützt im Fenster
    fn buffer(&mut self, len: usize) -> Option<usize> {
        let (lo, hi) = self.d.buffers;
        if hi > lo {
            let mut a = lo;
            while a + len <= hi { if self.free(a, len) { self.take(a, len); return Some(a); } a += 0x800; }
            return None;
        }
        let align = if self.d.style == Style::Atari { 1024 } else { 256 };
        self.top_down(len, align)
    }
    /// Atari: Player liegen ab `PMBASE + $400` (Einzelzeilen), `PMBASE` ist auf 2 KB ausgerichtet
    fn pmg(&mut self) -> Option<usize> {
        let mut base = self.d.window.1.checked_sub(0x800)? / 0x800 * 0x800;
        loop {
            let a = base + 0x400;
            if a < self.d.window.0 { return None; }
            if self.visible(a, 0x400) && self.free(a, 0x400) { self.take(a, 0x400); return Some(a); }
            base = base.checked_sub(0x800)?;
        }
    }
}

/// Position des `n`-ten Sprites beim Aktivieren (alle acht nebeneinander sichtbar)
fn sprite_position(n: usize) -> (usize, usize) { (if n < 4 { 160 + 24 * n } else { 40 + 24 * (n - 4) }, 120) }

/// Zeile im Player, in der Zeile 0 der Grafik liegt (sichtbar ab etwa 32)
fn pmg_start(rows: usize) -> usize { 64.min(256usize.saturating_sub(rows)) }

/// Ausrichtung eines Zeichensatzes
fn charset_align(style: Style) -> usize { match style { Style::Atari | Style::Vic20 => 1024, _ => 2048 } }

/// Ziele, Ausrichtung und Länge eines Mediums, das eine `at=`-Adresse nehmen kann
fn placeable(c: &Content, d: &SystemData) -> Option<(usize, usize)> {
    match c {
        Content::Sprite { frames, .. } => Some((frames.len(), 64)),
        Content::Charset { bytes, .. } => Some((bytes.len().min(d.charset_chars * 8), charset_align(d.style))),
        Content::Pmg { .. } => Some((0x400, 0x800)),
        Content::Palette { .. } => Some((768, 1)),
        Content::Song { asm } => Some((asm.size, 1)),
        Content::Screen { .. } | Content::Tiles { .. } | Content::Play { .. } => None,
    }
}

/// Wählt für alle Loader eines Programms den Speicherplatz und die Aktivierung. `uses`: in der Reihenfolge der `#include`-Zeilen.
/// Der Fehler nennt den Index des betroffenen Eintrags.
pub fn plan(uses: &[Use], d: &SystemData) -> Result<Plan, (usize, PlanError)> {
    let mut names: Vec<String> = vec![];
    for (i, u) in uses.iter().enumerate() {
        let n = u.source.name.replace('-', "_").to_ascii_lowercase();
        if names.contains(&n) { return Err((i, PlanError::NameTwice { name: n })); }
        names.push(n);
    }
    // Kacheln: Zeichensatz und Bildschirm werden einzeln geplant (der Zeichensatz mit `at=`, der Bildschirm fest oder im Puffer) und
    // danach wieder zu einem Loader mit einer Marke zusammengefasst
    let mut flat: Vec<Use> = vec![];
    let mut group: Vec<usize> = vec![];
    for (i, u) in uses.iter().enumerate() {
        match u.source.content.split_tiles() {
            Some((c, s)) => {
                flat.push(Use { source: Source { content: c, ..u.source.clone() }, ..u.clone() }); group.push(i);
                flat.push(Use { source: Source { content: s, ..u.source.clone() }, options: Options { at: None, ..u.options.clone() }, ..u.clone() }); group.push(i);
            }
            None => { flat.push(u.clone()); group.push(i); }
        }
    }
    let mut p = plan_flat(&flat, d, &names_of(&flat)).map_err(|(j, e)| (group[j], e))?;
    if flat.len() != uses.len() {
        let mut merged: Vec<Item> = vec![];
        for (it, g) in p.items.drain(..).zip(&group) {
            match merged.last_mut().filter(|_| merged_group(&uses[*g], &it)) {
                Some(first) => {
                    first.kind = "tiles";
                    first.screen_relative |= it.screen_relative;
                    first.blocks.extend(it.blocks);
                    first.before.extend(it.before);
                    first.clear.extend(it.clear);
                    // erst der Zeichensatz, dann der Bildschirm
                    first.show.extend(it.show);
                }
                None => merged.push(it),
            }
        }
        p.items = merged;
    }
    Ok(p)
}

/// Namen der Loader wie [`plan`] sie führt
fn names_of(uses: &[Use]) -> Vec<String> { uses.iter().map(|u| u.source.name.replace('-', "_").to_ascii_lowercase()).collect() }

/// Gehört der Plan `it` als zweiter Teil zu dem Eintrag `u` (Kacheln: Bildschirm hinter dem Zeichensatz)?
fn merged_group(u: &Use, it: &Item) -> bool { matches!(u.source.content, Content::Tiles { .. }) && it.kind == "screen" }

fn plan_flat(uses: &[Use], d: &SystemData, names: &[String]) -> Result<Plan, (usize, PlanError)> {
    let mut space = Space { d, used: vec![] };
    let atari = d.style == Style::Atari;
    // Atari Player/Missile: ihr Raster (2 KB) ist das gröbste, sie kommen zuerst
    let mut addr: Vec<Vec<usize>> = vec![vec![]; uses.len()];
    let mut pmg = 0usize;
    for (i, u) in uses.iter().enumerate() {
        if !matches!(u.source.content, Content::Pmg { .. }) { continue; }
        pmg += 1;
        if pmg > 1 { return Err((i, PlanError::TooManyPmg)); }
        let a = match u.options.at {
            Some(a) => {
                let a = a as usize;
                if a % 0x800 != 0x400 || !space.visible(a, 0x400) || !space.free(a, 0x400) { return Err((i, PlanError::Address { name: names[i].clone(), addr: a as u16 })); }
                space.take(a, 0x400);
                a
            }
            None => space.pmg().ok_or_else(|| (i, PlanError::NoSpace { name: names[i].clone(), bytes: 0x400 }))?,
        };
        addr[i] = vec![a];
    }
    // Bildschirme, die sofort angezeigt werden, liegen fest
    for (i, u) in uses.iter().enumerate() {
        let Content::Screen { chars, attrs, .. } = &u.source.content else { continue };
        if u.options.activate {
            let target = if atari { 0 } else { d.screen };
            if u.options.at.map_or(false, |a| atari || a as usize != d.screen) { return Err((i, PlanError::ScreenAt { name: names[i].clone() })); }
            addr[i] = vec![target, d.color_ram];
        }
        let _ = (chars, attrs);
    }
    // dann die festen Adressen (`at=`)
    for (i, u) in uses.iter().enumerate() {
        let Some(a) = u.options.at else { continue };
        if !addr[i].is_empty() { continue; }
        if let Content::Screen { chars, attrs, .. } = &u.source.content {
            let len = chars.len() + attrs.len();
            let a = a as usize;
            if !d.ram_at.iter().any(|r| a >= r.0 && a + len <= r.1) || !space.free(a, len) { return Err((i, PlanError::Address { name: names[i].clone(), addr: a as u16 })); }
            space.take(a, len);
            addr[i] = vec![a, a + chars.len()];
            continue;
        }
        let Some((len, align)) = placeable(&u.source.content, d) else { continue };
        let a = a as usize;
        let cassette = align == 64 && space.in_cassette(a, len);
        // der VIC-IV sieht den Zeichensatz auch in den Bänken 4/5, sonst zählt freies RAM nur ohne Anzeige
        let ram = (!u.options.activate || (d.style == Style::Mega65 && matches!(u.source.content, Content::Charset { .. }))) && d.ram_at.iter().any(|r| a >= r.0 && a + len <= r.1);
        // eine Palette wird sofort in die Register geschrieben; eine Adresse gibt es nur für den Puffer
        // ein Lied braucht nur freies RAM (der Grafikchip sieht es nicht)
        let fits = match u.source.content { Content::Palette { .. } => ram, Content::Song { .. } => d.ram_at.iter().any(|r| a >= r.0 && a + len <= r.1), _ => cassette || space.visible(a, len) || ram };
        if a % align != 0 || !fits || !space.free(a, len) { return Err((i, PlanError::Address { name: names[i].clone(), addr: a as u16 })); }
        space.take(a, len);
        addr[i] = vec![a];
    }
    // Puffer für Bildschirme und Paletten, die nur geladen werden
    for (i, u) in uses.iter().enumerate() {
        if !addr[i].is_empty() || u.options.activate { continue; }
        let (len, split) = match &u.source.content { Content::Screen { chars, attrs, .. } => (chars.len() + attrs.len(), chars.len()), Content::Palette { rgb } => (rgb.len(), 0), _ => continue };
        let Some(a) = space.buffer(len) else { return Err((i, PlanError::NoSpace { name: names[i].clone(), bytes: len })) };
        addr[i] = if split > 0 { vec![a, a + split] } else { vec![a] };
    }
    // Lieder ohne `at=` in den Puffer (freies RAM ohne Schutz)
    for (i, u) in uses.iter().enumerate() {
        let Content::Song { asm } = &u.source.content else { continue };
        if !addr[i].is_empty() { continue; }
        let Some(a) = space.buffer(asm.size) else { return Err((i, PlanError::NoSpace { name: names[i].clone(), bytes: asm.size })) };
        addr[i] = vec![a];
    }
    for (i, u) in uses.iter().enumerate() {
        let Content::Charset { bytes, .. } = &u.source.content else { continue };
        if !addr[i].is_empty() { continue; }
        let len = bytes.len().min(d.charset_chars * 8);
        // der VIC-IV des MEGA65 sieht den ganzen Chip-RAM-Bereich
        let found = d.charsets.iter().copied().find(|a| (d.style == Style::Mega65 || space.visible(*a, len)) && space.free(*a, len));
        let a = match found {
            Some(a) => { space.take(a, len); a }
            None if d.charsets.is_empty() => space.top_down(len, charset_align(d.style)).ok_or_else(|| (i, PlanError::NoSpace { name: names[i].clone(), bytes: len }))?,
            None => return Err((i, PlanError::NoSpace { name: names[i].clone(), bytes: len })),
        };
        addr[i] = vec![a];
    }
    for (i, u) in uses.iter().enumerate() {
        let Content::Sprite { frames, .. } = &u.source.content else { continue };
        if !addr[i].is_empty() { continue; }
        let Some(a) = space.cassette(frames.len()).or_else(|| space.top_down(frames.len(), 64)) else { return Err((i, PlanError::NoSpace { name: names[i].clone(), bytes: frames.len() })) };
        addr[i] = vec![a];
    }
    // Aktivierung
    let mut sprites = 0usize;
    let mut items = vec![];
    let mut charset_cut = None;
    for (i, u) in uses.iter().enumerate() {
        let a = &addr[i];
        let activate = u.options.activate;
        let mut item = Item { name: names[i].clone(), kind: u.source.content.kind(), path: u.path.clone(), activate, blocks: vec![], screen_relative: false, clear: vec![], before: vec![], show: vec![] };
        match &u.source.content {
            Content::Sprite { frames, multicolor, color, mc1, mc2 } => {
                if sprites >= 8 { return Err((i, PlanError::TooManySprites)); }
                let n = sprites; sprites += 1;
                let visible = space.visible(a[0], frames.len()) || space.in_cassette(a[0], frames.len());
                if visible { item.show = sprite_show(d, n, a[0], *multicolor, *color, *mc1, *mc2); }
                item.blocks = vec![Block { addr: a[0], bytes: frames.clone(), relative: false }];
            }
            Content::Charset { bytes, multicolor, mc1, mc2, fg, bg } => {
                let len = bytes.len().min(d.charset_chars * 8);
                if len < bytes.len() { charset_cut = Some(len / 8); }
                if d.style == Style::Mega65 || space.visible(a[0], len) { item.show = charset_show(d, a[0], *multicolor, *mc1, *mc2, *fg, *bg); }
                item.blocks = vec![Block { addr: a[0], bytes: bytes[..len].to_vec(), relative: false }];
            }
            Content::Screen { chars, attrs, border, background, fg } => {
                let buffer = if activate { None } else { Some((a[0], a[1])) };
                item.show = screen_show(d, chars.len(), !attrs.is_empty(), buffer, *border, *background, *fg);
                if d.style == Style::Mega65 && activate { item.before = vec![MEGA65_40.to_string()]; }
                if atari && activate { item.screen_relative = true; item.before = vec!["ZS=PEEK(88)+256*PEEK(89)".to_string()]; }
                let second = if activate { d.color_ram } else { a[1] };
                item.blocks = vec![Block { addr: a[0], bytes: chars.clone(), relative: item.screen_relative }];
                if !attrs.is_empty() { item.blocks.push(Block { addr: second, bytes: attrs.clone(), relative: false }); }
            }
            Content::Pmg { players, colors, sizes, prior } => {
                let base = a[0] - 0x400;
                for (p, rows) in players.iter().take(4).enumerate() {
                    let start = a[0] + 0x100 * p;
                    let off = pmg_start(rows.len());
                    if off > 0 { item.clear.push((start, off)); }
                    if off + rows.len() < 0x100 { item.clear.push((start + off + rows.len(), 0x100 - off - rows.len())); }
                    if !rows.is_empty() { item.blocks.push(Block { addr: start + off, bytes: rows.clone(), relative: false }); }
                }
                item.show = pmg_show(base, colors, sizes, *prior);
            }
            Content::Palette { rgb } => {
                if activate { item.blocks = vec![Block { addr: MEGA65_PALETTE, bytes: rgb.clone(), relative: false }]; }
                else {
                    item.blocks = vec![Block { addr: a[0], bytes: rgb.clone(), relative: false }];
                    item.show = vec![format!("FOR ZA=0 TO {}: POKE {MEGA65_PALETTE}+ZA,PEEK({}+ZA): NEXT ZA", rgb.len() - 1, a[0])];
                }
            }
            // wird vor dem Planen in Zeichensatz und Bildschirm geteilt
            Content::Tiles { .. } => {}
            Content::Song { asm } => {
                let bytes = (asm.assemble)(a[0]).map_err(|reason| (i, PlanError::Song { name: names[i].clone(), reason }))?;
                item.blocks = vec![Block { addr: a[0], bytes, relative: false }];
                // der erste Einsprung startet das Lied (Rasterinterrupt, ein Takt je Bild)
                item.show = vec![format!("SYS {}", a[0])];
            }
            Content::Play { setup, play } => { item.before = setup.clone(); item.show = play.clone(); }
        }
        items.push(item);
    }
    let (protect, protect_line, protect_note) = protection(&items, d);
    let bytes: usize = items.iter().flat_map(|i| &i.blocks).map(|b| b.bytes.len()).sum();
    Ok(Plan { items, style: d.style, protect, protect_line, protect_note, charset_cut, load_ms: (bytes as u64 * d.us_per_byte as u64 / 1000) as u32 })
}

/// MEGA65: 40 Spalten (ESC 4) und leerer Bildschirm
const MEGA65_40: &str = "PRINT CHR$(27);\"4\";CHR$(147);";

fn sprite_show(d: &SystemData, n: usize, a: usize, multicolor: bool, color: u8, mc1: u8, mc2: u8) -> Vec<String> {
    let bit = 1u32 << n;
    let (x, y) = sprite_position(n);
    let mc = multicolor as u8;
    match d.style {
        Style::C128 => {
            let mut s = vec![format!("POKE {},{}: SPRITE {},1,{},0,0,0,{mc}", d.pointers + n, a / 64, n + 1, color as u32 + 1)];
            if multicolor { s.push(format!("SPRCOLOR {},{}", mc1 as u32 + 1, mc2 as u32 + 1)); }
            s.push(format!("MOVSPR {},{x},{y}", n + 1));
            s
        }
        Style::Mega65 => {
            let mut s = vec![format!("SPRITE {n},1,{color},0,0,0,{mc}: MOVSPR {n},{x},{y}")];
            if multicolor { s.push(format!("SPRCOLOR {mc1},{mc2}")); }
            // erstes Bild in die Daten, auf die BASIC für dieses Sprite zeigt
            s.push(format!("BANK 0: FOR ZA=0 TO 63: POKE {}+ZA,PEEK({a}+ZA): NEXT ZA: BANK 128", MEGA65_SPRITES + 64 * n));
            s
        }
        _ => {
            let mut s = vec![format!("POKE {},{}: POKE {},{}", d.pointers + n, a / 64, 53287 + n, color)];
            if multicolor { s.push(format!("POKE 53285,{mc1}: POKE 53286,{mc2}: POKE 53276,PEEK(53276) OR {bit}")); }
            else { s.push(format!("POKE 53276,PEEK(53276) AND {}", 255 - bit)); }
            s.push(format!("POKE {},{x}: POKE {},{y}: POKE 53264,PEEK(53264) AND {}", 53248 + 2 * n, 53249 + 2 * n, 255 - bit));
            s.push(format!("POKE 53269,PEEK(53269) OR {bit}"));
            s
        }
    }
}

fn charset_show(d: &SystemData, a: usize, multicolor: bool, mc1: u8, mc2: u8, fg: u8, bg: u8) -> Vec<String> {
    let vic_mc = || format!("POKE 53270,PEEK(53270) OR 16: POKE 53282,{mc1}: POKE 53283,{mc2}");
    match d.style {
        Style::C64 => {
            let mut s = vec![format!("POKE 53272,(PEEK(53272) AND 240) OR {}", a / 1024)];
            if multicolor { s.push(vic_mc()); }
            s
        }
        // der Editor des C128 schreibt `$D018` aus `$0A2C` neu und schaltet Multicolor wieder ab; `POKE 216,255` hält seinen
        // Interrupt von den VIC-Registern fern, dann muss `$D018` selbst geschrieben werden
        Style::C128 => {
            let mut s = vec![format!("POKE 2604,(PEEK(2604) AND 240) OR {}", a / 1024)];
            if multicolor {
                s.push(format!("POKE 216,255: POKE 53272,(PEEK(53272) AND 240) OR {}", a / 1024));
                s.push(vic_mc());
            }
            s
        }
        Style::Vic20 => {
            let mut s = vec![format!("POKE 36869,(PEEK(36869) AND 240) OR {}", 12 + (a.saturating_sub(0x1000)) / 0x400)];
            // Multicolor: Rahmenfarbe = Multicolor 1, Hilfsfarbe = Zeichenfarbe; die Zellfarbe setzt dein Programm im Farb-RAM (+8)
            if multicolor { s.push(format!("POKE 36879,{}: POKE 36878,(PEEK(36878) AND 15) OR {}", (bg as u32 & 15) * 16 + 8 + (mc1 as u32 & 7), (fg as u32 & 15) * 16)); }
            s
        }
        // 256 Zeichen statt 128 mit eingebauter Umkehrung (`$FF07` Bit 7)
        Style::Ted => {
            let mut s = vec![format!("POKE 65298,PEEK(65298) AND 251: POKE 65299,(PEEK(65299) AND 3) OR {}: POKE 65287,PEEK(65287) OR 128", a / 256)];
            if multicolor { s.push(format!("POKE 65287,PEEK(65287) OR 16: POKE 65302,{mc1}: POKE 65303,{mc2}")); }
            s
        }
        Style::Mega65 => {
            let mut s = vec!["BANK 128".to_string()];
            if multicolor { s.push(vic_mc()); }
            // nach `$D016`: das Schreiben dort setzt die unteren 16 Bit des Zeigers neu
            s.push(format!("POKE 53352,{},{},{}", a & 255, (a >> 8) & 255, a >> 16));
            s
        }
        Style::Atari => {
            let mut s = vec![format!("POKE 756,{}", a / 256)];
            if multicolor { s.push(format!("POKE 708,{mc1}: POKE 709,{mc2}: POKE 710,{fg}: POKE 712,{bg}")); }
            s
        }
    }
}

/// `buffer`: Zeichen und Farben liegen dort und werden erst beim Anzeigen kopiert
fn screen_show(d: &SystemData, len: usize, colors: bool, buffer: Option<(usize, usize)>, border: u8, background: u8, fg: u8) -> Vec<String> {
    let last = len - 1;
    let fill = |s: &mut Vec<String>| { if !colors { s.push(format!("FOR ZA={} TO {}: POKE ZA,{fg}: NEXT ZA", d.color_ram, d.color_ram + last)); } };
    let copy = |s: &mut Vec<String>| if let Some((a, c)) = buffer {
        if colors { s.push(format!("FOR ZA=0 TO {last}: POKE {}+ZA,PEEK({a}+ZA): POKE {}+ZA,PEEK({c}+ZA): NEXT ZA", d.screen, d.color_ram)); }
        else { s.push(format!("FOR ZA=0 TO {last}: POKE {}+ZA,PEEK({a}+ZA): NEXT ZA", d.screen)); }
    };
    match d.style {
        Style::C64 | Style::C128 => { let mut s = vec![format!("POKE 53280,{border}: POKE 53281,{background}")]; copy(&mut s); s }
        Style::Vic20 => { let mut s = vec![format!("POKE 36879,{}", (background as u32 & 15) * 16 + 8 + (border as u32 & 7))]; copy(&mut s); s }
        Style::Ted => { let mut s = vec![format!("POKE 65305,{border}: POKE 65301,{background}")]; copy(&mut s); fill(&mut s); s }
        Style::Mega65 => {
            let mut s = vec![format!("BORDER {border}: BACKGROUND {background}")];
            if let Some((a, c)) = buffer {
                s.push(MEGA65_40.to_string());
                s.push(format!("BANK 0: FOR ZA=0 TO {last}: POKE {}+ZA,PEEK({a}+ZA): NEXT ZA: BANK 128", d.screen));
                if colors { s.push(format!("FOR ZA=0 TO {last}: POKE {MEGA65_COLOR}+ZA,PEEK({c}+ZA): NEXT ZA")); }
            }
            s
        }
        Style::Atari => {
            let mut s = vec![format!("POKE 709,{fg}: POKE 710,{background}: POKE 712,{background}")];
            if let Some((a, _)) = buffer { s.push(format!("ZS=PEEK(88)+256*PEEK(89): FOR ZA=0 TO {last}: POKE ZS+ZA,PEEK({a}+ZA): NEXT ZA")); }
            s
        }
    }
}

/// Player ohne Missiles (`GRACTL` 2, `SDMCTL` 58: Anzeigeliste, Player, Einzelzeilen)
fn pmg_show(base: usize, colors: &[u8; 4], sizes: &[u8; 4], prior: u8) -> Vec<String> {
    let mut s = vec![format!("POKE 54279,{}: POKE 53277,2: POKE 559,58: POKE 623,{prior}", base / 256)];
    for p in 0..4 { s.push(format!("POKE {},{}: POKE {},{}: POKE {},{}", 704 + p, colors[p], 53256 + p, sizes[p], 53248 + p, 80 + 32 * p)); }
    s
}

/// Schutzgrenze, die Zeile, die sie setzt, und ihr Kurztext
fn protection(items: &[Item], d: &SystemData) -> (Option<usize>, Option<String>, String) {
    let targets: Vec<(usize, usize)> = items.iter().flat_map(|i| i.blocks.iter().filter(|b| !b.relative).map(|b| (b.addr, b.bytes.len())).chain(i.clear.iter().copied()))
        .filter(|(a, _)| *a >= d.protect_range.0 && *a < d.protect_range.1).collect();
    let Some(low) = targets.iter().map(|t| t.0).min() else { return (None, None, String::new()) };
    match d.protect {
        Protect::Top => {
            let limit = low & !0xFF;
            let p = limit >> 8;
            (Some(limit), Some(format!("IF PEEK(56)>{p} THEN POKE 56,{p}: POKE 52,{p}: POKE 55,0: POKE 51,0")), String::new())
        }
        Protect::Ramtop => {
            // Vielfache von 4 Seiten: sonst läuft der Bildschirm von `GRAPHICS 0` über eine 4-KB-Grenze
            let p = (low >> 8) & !3;
            (Some(p << 8), Some(format!("IF PEEK(106)>{p} THEN POKE 106,{p}: GRAPHICS 0")), String::new())
        }
        Protect::Graphic => {
            // Textanfang: C128 `$2D/$2E`, Plus/4 `$2B/$2C`
            let cell = if d.style == Style::C128 { 46 } else { 44 };
            (Some(d.protect_range.0), Some(format!("IF PEEK({cell})<{} THEN GRAPHIC 1: GRAPHIC 0", d.relocated >> 8)), "GRAPHIC".to_string())
        }
        Protect::Mem => {
            let mask = |bank: usize| targets.iter().filter(|t| t.0 >> 16 == bank).fold(0u32, |m, t| {
                let (first, last) = ((t.0 & 0xFFFF) / 0x2000, ((t.0 + t.1 - 1) & 0xFFFF) / 0x2000);
                (first..=last).fold(m, |m, s| m | 1 << s)
            });
            let note = format!("MEM {},{}", mask(4), mask(5));
            (Some(low), Some(note.clone()), note)
        }
    }
}

/// Form des erzeugten Textes (siehe Moduldoku)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode { Build, Copy }

/// Werte je DATA-Zeile
const ROW: usize = 16;
/// Platzhalter für den DATA-Zeiger (drei Ziffern, damit sich die Programmlänge beim Eintragen nicht ändert)
const POINTER: &str = "000";

/// BASIC V2 kennt kein `RESTORE zeile`
fn by_pointer(style: Style) -> bool { matches!(style, Style::C64 | Style::Vic20) }

/// Die BASIC-Zeilen der Loader samt `END` davor (ohne Zeilennummern, mit `@marken`)
pub fn generate(p: &Plan, mode: Mode) -> String {
    let mut s = String::from("END\n");
    for it in &p.items {
        let n = &it.name;
        s.push_str(&format!("@load_{n}:\n"));
        if let Some(line) = &p.protect_line { s.push_str(line); s.push('\n'); }
        // ohne Daten (PLAY) gibt es nichts zu lesen: der DATA-Zeiger des Programms bleibt unberührt
        let plain = it.blocks.is_empty() && it.clear.is_empty();
        match mode {
            _ if plain => {}
            _ if !by_pointer(p.style) => s.push_str(&format!("RESTORE @load_{n}_data\n")),
            Mode::Build => s.push_str(&format!("@load_{n}_ptr: POKE 65,{POINTER}: POKE 66,{POINTER}\n")),
            Mode::Copy => s.push_str(&format!("RESTORE\n@load_{n}_s: READ ZS$: IF ZS$<>\"@load_{n}\" THEN GOTO @load_{n}_s\n")),
        }
        for l in &it.before { s.push_str(l); s.push('\n'); }
        // MEGA65: Adressen unter 64 KB liegen in der eingestellten Bank
        let banked = p.style == Style::Mega65 && it.blocks.iter().any(|b| b.addr < 0x10000);
        if banked { s.push_str("BANK 0\n"); }
        for b in &it.blocks {
            let last = b.addr + b.bytes.len() - 1;
            if b.relative { s.push_str(&format!("FOR ZA={} TO {last}: READ ZB: POKE ZS+ZA,ZB: NEXT ZA\n", b.addr)); }
            else { s.push_str(&format!("FOR ZA={} TO {last}: READ ZB: POKE ZA,ZB: NEXT ZA\n", b.addr)); }
        }
        for (a, len) in &it.clear { s.push_str(&format!("FOR ZA={a} TO {}: POKE ZA,0: NEXT ZA\n", a + len - 1)); }
        if banked { s.push_str("BANK 128\n"); }
        let show = |s: &mut String| { s.push_str(&format!("@show_{n}:\n")); for l in &it.show { s.push_str(l); s.push('\n'); } s.push_str("RETURN\n"); };
        if it.activate && !it.show.is_empty() {
            if !plain { s.push_str("RESTORE\n"); }
            show(&mut s);
        } else {
            s.push_str(if plain { "RETURN\n" } else { "RESTORE: RETURN\n" });
            if !it.show.is_empty() { show(&mut s); }
        }
        let bytes: Vec<u8> = it.blocks.iter().flat_map(|b| b.bytes.iter().copied()).collect();
        let mut label = format!("@load_{n}_data: ");
        if mode == Mode::Copy && by_pointer(p.style) { s.push_str(&format!("{label}DATA \"@load_{n}\"\n")); label.clear(); }
        for row in bytes.chunks(ROW) {
            s.push_str(&format!("{label}DATA {}\n", row.iter().map(|b| b.to_string()).collect::<Vec<_>>().join(",")));
            label.clear();
        }
    }
    s
}

/// Marke im Text nach dem Einbinden: hier stand ein `#include … loader` (Index in der Liste der Loader). Eine Kommentarzeile, die
/// keine Quelle so enthält; in einem ausgeschlossenen `#if`-Zweig verschwindet sie.
pub(crate) fn marker(i: usize) -> String { format!(";\u{1}{i}") }
fn marker_index(line: &str) -> Option<usize> { line.strip_prefix(";\u{1}").and_then(|r| r.parse().ok()) }

/// Programm mit angehängten Loadern, fertig zum Übersetzen
#[derive(Debug, Clone)]
pub struct Prepared {
    pub text: String,
    pub map: LineMap,
    pub plan: Plan,
    /// Zeilen vor dem erzeugten Block
    pub user_lines: usize,
    /// Zeile der ersten `#include … loader`-Stelle (Meldungen über das ganze Programm zeigen dorthin)
    pub site: usize,
    /// Warnungen (`B200`), Zeilen wie im Text nach dem Einbinden
    pub warnings: Vec<Diagnostic>,
}

/// Plant die Loader des eingebundenen Textes `text` (mit Herkunft `map`) und hängt ihren Block an. `uses`: die Loader in der Reihenfolge
/// ihrer Marken. Loader in ausgeschlossenen `#if`-Zweigen entfallen. Fehler zeigen auf die Zeile im übergebenen Text.
pub fn prepare(text: &str, map: &LineMap, uses: &[Use], o: &PlainOptions, keywords: std::collections::HashSet<String>, m: &Machine, data: Option<&SystemData>) -> Result<Prepared, Vec<Diagnostic>> {
    let active = crate::preprocess::run(text, &o.preprocess(keywords)).map(|p| p.text).unwrap_or_else(|_| text.to_string());
    let mut sites: Vec<(usize, usize)> = vec![];      // (Index in `uses`, Zeile ab 1)
    for (l, line) in active.lines().enumerate() {
        if let Some(i) = marker_index(line.trim_end()) { if i < uses.len() { sites.push((i, l + 1)); } }
    }
    let user_lines = text.lines().count();
    if sites.is_empty() { return Ok(Prepared { text: text.to_string(), map: map.clone(), plan: Plan::default(), user_lines, site: 1, warnings: vec![] }); }
    let used: Vec<Use> = sites.iter().map(|s| uses[s.0].clone()).collect();
    let errors: Vec<Diagnostic> = sites.iter().zip(&used).filter_map(|((_, line), u)| {
        unavailable(m, data, Some(u.source.content.kind())).map(|why| Diagnostic::error("B198", &o.file, *line, match why {
            Unavailable::System => msg!("diag-basic-b198-loader-system", system = m.system),
            Unavailable::Dialect => msg!("diag-basic-b198-loader-dialect", dialect = m.dialect),
            Unavailable::Kind => msg!("diag-basic-b198-loader-kind", system = m.system),
            Unavailable::Vic20Charset => msg!("diag-basic-b198-loader-vic20-charset"),
        }))
    }).collect();
    if !errors.is_empty() { return Err(errors); }
    let data = data.expect("checked");
    let p = plan(&used, data).map_err(|(i, e)| {
        let text = match e {
            PlanError::NameTwice { name } => msg!("diag-basic-b199-loader-name-twice", name = name),
            PlanError::Address { name, addr } => msg!("diag-basic-b199-loader-address", name = name, addr = format!("{addr:04X}")),
            PlanError::ScreenAt { name } => msg!("diag-basic-b199-loader-screen-at", name = name),
            PlanError::NoSpace { name, bytes } => msg!("diag-basic-b199-loader-no-space", name = name, bytes = bytes),
            PlanError::TooManySprites => msg!("diag-basic-b199-loader-sprites"),
            PlanError::TooManyPmg => msg!("diag-basic-b199-loader-pmg"),
            PlanError::Song { name, reason } => msg!("diag-basic-b199-loader-song", name = name, reason = reason),
        };
        vec![Diagnostic::error("B199", &o.file, sites[i].1, text)]
    })?;
    let block = generate(&p, Mode::Build);
    let mut full = text.to_string();
    if !full.ends_with('\n') && !full.is_empty() { full.push('\n'); }
    let mut map = map.clone();
    // Herkunft je erzeugter Zeile: die `#include`-Stelle ihres Loaders (`END` und der Kopf gehören zur ersten)
    let mut current = 0usize;
    for line in block.lines() {
        if let Some(n) = line.strip_prefix("@load_").and_then(|r| r.strip_suffix(':')) { if let Some(i) = p.items.iter().position(|it| it.name == n) { current = i; } }
        let origin = map.get(sites[current].1 - 1).cloned().unwrap_or_else(|| SourceLine::new(&o.file, sites[current].1));
        map.push(SourceLine { generated: true, ..origin });
        full.push_str(line);
        full.push('\n');
    }
    let warnings = variable_warnings(&active, &o.file, p.style == Style::Atari);
    Ok(Prepared { text: full, map, plan: p, user_lines, site: sites[0].1, warnings })
}

/// `B200`: Das Programm benutzt selbst eine Variable, die der Loader überschreibt (`ZA`, `ZB`; Commodore-BASIC unterscheidet nur zwei Zeichen,
/// Atari-BASIC alle, dazu `ZS` für den Bildschirm)
fn variable_warnings(src: &str, file: &str, atari: bool) -> Vec<Diagnostic> {
    for (i, l) in src.lines().enumerate() {
        let t = l.trim_start();
        if t.starts_with(';') || t.starts_with('#') { continue; }
        let ch: Vec<char> = l.chars().collect();
        let (mut k, mut quote) = (0, false);
        while k < ch.len() {
            let c = ch[k];
            if c == '"' { quote = !quote; k += 1; continue; }
            if quote || !(c.is_ascii_alphabetic() || c == '_' || c == '@' || c == '$' || c == '%') { k += 1; continue; }
            let mut j = k + 1;
            while j < ch.len() && (ch[j].is_ascii_alphanumeric() || ch[j] == '_' || (c == '$' && ch[j].is_ascii_hexdigit())) { j += 1; }
            if !c.is_ascii_alphabetic() || (k > 0 && ch[k - 1] == '.') { k = j; continue; }   // @Marke, $Hex, %binär, asm.label
            let w: String = ch[k..j].iter().collect::<String>().to_ascii_uppercase();
            if w == "REM" { break; }
            if w == "DATA" { while j < ch.len() && ch[j] != ':' { j += 1; } k = j; continue; }
            let used = if atari { matches!(w.as_str(), "ZA" | "ZB" | "ZS") } else { w.starts_with("ZA") || w.starts_with("ZB") };
            if used && !matches!(ch.get(j), Some('$' | '%')) {
                return vec![Diagnostic::warning("B200", file, i + 1, msg!("diag-basic-b200-loader-variable", name = w))];
            }
            k = j;
        }
    }
    vec![]
}

/// Was der Build nach dem Übersetzen über die Loader weiß
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Report {
    pub items: Vec<ReportItem>,
    /// Untergrenze des geschützten Bereichs
    pub protect: Option<usize>,
    /// Art des Schutzes als kurzer Text (`GRAPHIC`, `MEM 0,1`), leer bei einer Adresse
    pub protect_note: String,
    /// erste freie Adresse hinter dem Programm
    pub end: usize,
    /// freier Speicher zwischen Programm und Schutzgrenze (bzw. Ende des BASIC-Speichers), für Variablen und Zeichenketten
    pub free: usize,
    pub load_ms: u32,
    /// erste und letzte BASIC-Zeilennummer des erzeugten Blocks
    pub lines: Option<(u32, u32)>,
    /// Byte, die der erzeugte Block (`END`, Loader, DATA) im Programm belegt
    pub growth: usize,
    /// nur so viele Zeichen des Zeichensatzes werden geladen (VC-20)
    pub charset_cut: Option<usize>,
}

impl Report {
    /// Schutz als Text (`$3800`, `$1C00 (GRAPHIC)`, `MEM 0,1`)
    pub fn protect_text(&self) -> Option<String> {
        let a = self.protect?;
        Some(if self.protect_note.starts_with("MEM") { self.protect_note.clone() } else if self.protect_note.is_empty() { format!("${a:04X}") } else { format!("${a:04X} ({})", self.protect_note) })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReportItem { pub name: String, pub kind: &'static str, pub activate: bool, pub show: bool, /** (Adresse, Bytes) */ pub blocks: Vec<(usize, usize)>, /** die Daten gehen auf den Bildschirm, dessen Adresse erst zur Laufzeit feststeht */ pub on_screen: bool }

impl ReportItem {
    /// Zielbereiche als Text (`$0340–$03BF`); Atari-Bildschirm: `SAVMSC`
    pub fn ranges(&self) -> Vec<String> {
        let mut r: Vec<String> = self.blocks.iter().map(|(a, n)| format!("${a:04X}–${:04X}", a + n - 1)).collect();
        if self.on_screen { r.push("SAVMSC".to_string()); }
        r
    }
}

/// Unter so vielen freien Bytes warnt der Build (`B201`)
const LITTLE: usize = 1024;

/// Programmende gegen Ziele, freier Speicher, Warnung. `load`: Anfang des Programms, `end`: erste freie Adresse dahinter
fn check_targets(p: &Prepared, load: usize, end: usize, code: &[(u16, usize)], file: &str, d: &SystemData) -> Result<(Report, Vec<Diagnostic>), Vec<Diagnostic>> {
    let fail = |m: vc_core::Msg| vec![Diagnostic::error("B199", file, p.site, m)];
    let ranges: Vec<(&str, usize, usize)> = p.plan.items.iter().flat_map(|it| it.blocks.iter().filter(|b| !b.relative).map(|b| (b.addr, b.bytes.len())).chain(it.clear.iter().copied()).map(move |(a, n)| (it.name.as_str(), a, n))).collect();
    for (name, a, len) in &ranges {
        if let Some((c, _)) = code.iter().find(|(c, n)| overlaps((*a, a + len), (*c as usize, *c as usize + n))) { return Err(fail(msg!("diag-basic-b199-loader-code", name = *name, code = format!("{c:04X}")))); }
    }
    let protect = p.plan.protect;
    // Grafik-Reservierung: das Programm wandert hinter den Bereich, bevor geladen wird
    let moved = d.protect == Protect::Graphic && protect.is_some();
    let end = if moved { end - load + d.relocated } else { end };
    let top = match d.protect {
        _ if moved => d.basic_top,
        // unter `RAMTOP` liegen Anzeigeliste und Bildschirm von `GRAPHICS 0`
        Protect::Ramtop => protect.unwrap_or(d.basic_top).saturating_sub(1024),
        Protect::Mem => d.basic_top,
        _ => protect.unwrap_or(d.basic_top),
    };
    // Programm (samt DATA und Loadern) darf das niedrigste Ziel darüber nicht erreichen
    let limit = if moved || d.protect == Protect::Ramtop { None } else { ranges.iter().filter(|r| r.1 >= load && r.1 < d.basic_top).map(|r| r.1).min() };
    let limit = limit.or_else(|| (moved || d.protect == Protect::Ramtop).then_some(top));
    if let Some(limit) = limit { if end > limit { return Err(fail(msg!("diag-basic-b199-loader-program", end = format!("{end:04X}"), target = format!("{limit:04X}"), bytes = end - limit))); } }
    let free = top.saturating_sub(end);
    let mut warnings = vec![];
    if protect.is_some() && free < LITTLE { warnings.push(Diagnostic::warning("B201", file, p.site, msg!("diag-basic-b201-loader-memory", free = free))); }
    let report = Report {
        items: p.plan.items.iter().map(|it| ReportItem { name: it.name.clone(), kind: it.kind, activate: it.activate, show: !it.show.is_empty(), blocks: it.blocks.iter().filter(|b| !b.relative).map(|b| (b.addr, b.bytes.len())).collect(), on_screen: it.screen_relative }).collect(),
        protect, protect_note: p.plan.protect_note.clone(), end, free, load_ms: p.plan.load_ms, lines: None, growth: 0, charset_cut: p.plan.charset_cut,
    };
    Ok((report, warnings))
}

/// Adresse und Nummer jeder Zeile des übersetzten Programms
fn prg_lines(prg: &[u8], load: u16) -> Vec<(u32, usize)> {
    let mut out = vec![];
    let mut at = 2usize;
    while at + 4 <= prg.len() {
        let link = u16::from_le_bytes([prg[at], prg[at + 1]]) as usize;
        if link == 0 { break; }
        out.push((u16::from_le_bytes([prg[at + 2], prg[at + 3]]) as u32, at - 2 + load as usize));
        let next = link.saturating_sub(load as usize) + 2;
        if next <= at { break; }
        at = next;
    }
    out
}

/// Trägt die DATA-Zeiger ein (nur BASIC V2) und prüft das Programmende gegen die Ziele. `labels`: Marken des übersetzten Programms, `code`:
/// Blöcke aus `#asm` (Adresse, Länge), die der Loader nicht überschreiben darf. `listing`: Klartext mit Zeilennummern, wird mitgeändert.
/// Liefert den Bericht und Warnungen; Fehler zeigen auf die erste `#include … loader`-Stelle.
pub fn finish(prg: &mut [u8], listing: &mut String, labels: &[(String, u32)], p: &Prepared, load: u16, code: &[(u16, usize)], file: &str, d: &SystemData) -> Result<(Report, Vec<Diagnostic>), Vec<Diagnostic>> {
    let line_of = |name: String| labels.iter().find(|l| l.0 == name).map(|l| l.1);
    let lines = prg_lines(prg, load);
    let addr_of = |n: u32| lines.iter().find(|l| l.0 == n).map(|l| l.1);
    let fail = |m: vc_core::Msg| vec![Diagnostic::error("B199", file, p.site, m)];
    for it in p.plan.items.iter().filter(|_| by_pointer(p.plan.style)) {
        let (Some(ptr), Some(data_line)) = (line_of(format!("load_{}_ptr", it.name)), line_of(format!("load_{}_data", it.name))) else { return Err(fail(msg!("diag-basic-b199-loader-lost", name = it.name.clone()))) };
        let (Some(at), Some(data)) = (addr_of(ptr), addr_of(data_line)) else { return Err(fail(msg!("diag-basic-b199-loader-lost", name = it.name.clone()))) };
        // der DATA-Zeiger steht auf dem Nullbyte, das die Zeile davor abschließt
        let target = data - 1;
        let start = at - load as usize + 2 + 4;
        let end = start + prg[start..].iter().position(|b| *b == 0).unwrap_or(0);
        let values = [format!("{:03}", target & 0xFF), format!("{:03}", target >> 8)];
        let mut from = start;
        for v in &values {
            let Some(pos) = prg[from..end].windows(3).position(|w| w == POINTER.as_bytes()).map(|x| x + from) else { return Err(fail(msg!("diag-basic-b199-loader-lost", name = it.name.clone()))) };
            prg[pos..pos + 3].copy_from_slice(v.as_bytes());
            from = pos + 3;
        }
        // Klartext: dieselbe Zeile
        let prefix = format!("{ptr} ");
        *listing = listing.lines().map(|l| {
            if !l.starts_with(&prefix) { return format!("{l}\n"); }
            let mut l = l.to_string();
            let mut from = prefix.len();
            for v in &values { if let Some(x) = l[from..].find(&format!(",{POINTER}")) { let x = x + from + 1; l.replace_range(x..x + 3, v); from = x + 3; } }
            format!("{l}\n")
        }).collect();
    }
    let end = load as usize + prg.len().saturating_sub(2);
    let (mut report, warnings) = check_targets(p, load as usize, end, code, file, d)?;
    let first = p.plan.items.first().and_then(|it| line_of(format!("load_{}", it.name)));
    report.lines = first.and_then(|f| lines.last().map(|l| (f, l.0)));
    // ab der Zeile mit dem `END` vor dem ersten Loader
    report.growth = first.and_then(|f| lines.iter().position(|l| l.0 == f)).and_then(|i| lines.get(i.checked_sub(1)?)).map_or(0, |l| (load as usize + prg.len().saturating_sub(2)).saturating_sub(l.1 + 2));
    Ok((report, warnings))
}

/// Zeilen eines Atari-Programms im SAVE-Format: (Nummer, Position in der Datei); dazu das Ende der Zeilen
fn atari_lines(file: &[u8]) -> (Vec<(u32, usize)>, usize) {
    let word = |i: usize| file.get(i..i + 2).map_or(0, |w| u16::from_le_bytes([w[0], w[1]]) as usize);
    // Kopf: LOMEM, VNTP, VNTD, VVTP, STMTAB, STMCUR, STARP; die Tabellen folgen ab Position 14 (VNTP)
    let mut at = 14 + word(8).saturating_sub(word(2));
    let mut out = vec![];
    while at + 3 <= file.len() {
        let n = word(at) as u32;
        if n >= 32768 || file[at + 2] == 0 { break; }
        out.push((n, at));
        at += file[at + 2] as usize;
    }
    (out, at)
}

/// Wie [`finish`] für das Atari-Programm im SAVE-Format; der Anfang im Speicher ist `MEMLO` (`basicStart` des Systems)
pub fn finish_atari(program: &[u8], labels: &[(String, u32)], p: &Prepared, code: &[(u16, usize)], file: &str, d: &SystemData) -> Result<(Report, Vec<Diagnostic>), Vec<Diagnostic>> {
    let end = d.basic_start + program.len().saturating_sub(14);
    let (mut report, warnings) = check_targets(p, d.basic_start, end, code, file, d)?;
    let (lines, stop) = atari_lines(program);
    let first = p.plan.items.first().and_then(|it| labels.iter().find(|l| l.0 == format!("load_{}", it.name)).map(|l| l.1));
    report.lines = first.and_then(|f| lines.last().map(|l| (f, l.0)));
    report.growth = first.and_then(|f| lines.iter().position(|l| l.0 == f)).and_then(|i| lines.get(i.checked_sub(1)?)).map_or(0, |l| stop.saturating_sub(l.1));
    Ok((report, warnings))
}

/// Schlüsselwörter eines CBM-Dialekts in der Form der Vorverarbeitung
pub fn keywords(d: &crate::Dialect) -> std::collections::HashSet<String> { d.tokens.iter().map(|(k, _)| k.trim_end_matches(|c| matches!(c, '(' | '#' | '$')).to_ascii_uppercase()).collect() }

impl Prepared {
    /// Hat das Programm Loader (in aktiven Zweigen)?
    pub fn has_loaders(&self) -> bool { !self.plan.items.is_empty() }

    /// Meldungen zum erzeugten Block entfernen (sie nützen dort niemandem)
    fn keep(&self, w: &mut Vec<Diagnostic>, file: &str) {
        let generated = self.map.len();
        w.retain(|w| !(w.file == file && w.line > self.user_lines && w.line <= generated && !matches!(w.code, "B195" | "B196")));
    }

    /// Nach dem Übersetzen: DATA-Zeiger eintragen, Programmende prüfen, Meldungen zum erzeugten Block entfernen und
    /// die Warnungen des Planers ergänzen. `code`: Speicher aus `#asm` … `data`. Ohne Loader passiert nichts.
    pub fn apply(&self, r: &mut crate::PlainCbm, load: u16, code: &[(u16, usize)], file: &str, d: Option<&SystemData>) -> Result<Option<Report>, Vec<Diagnostic>> {
        let (true, Some(d)) = (self.has_loaders(), d) else { return Ok(None) };
        self.keep(&mut r.warnings, file);
        let (report, warnings) = finish(&mut r.prg, &mut r.listing, &r.labels, self, load, code, file, d)?;
        r.warnings.extend(self.warnings.iter().cloned());
        r.warnings.extend(warnings);
        r.labels.retain(|l| !helper_label(&l.0));
        Ok(Some(report))
    }

    /// Wie [`Prepared::apply`] für ein Atari-Programm
    pub fn apply_atari(&self, r: &mut crate::PlainAtari, code: &[(u16, usize)], file: &str, d: Option<&SystemData>) -> Result<Option<Report>, Vec<Diagnostic>> {
        let (true, Some(d)) = (self.has_loaders(), d) else { return Ok(None) };
        self.keep(&mut r.warnings, file);
        let (report, warnings) = finish_atari(&r.file, &r.labels, self, code, file, d)?;
        r.warnings.extend(self.warnings.iter().cloned());
        r.warnings.extend(warnings);
        r.labels.retain(|l| !helper_label(&l.0));
        Ok(Some(report))
    }
}

/// Marken, die nur der Build braucht
fn helper_label(name: &str) -> bool { name.starts_with("load_") && (name.ends_with("_ptr") || name.ends_with("_data")) }
