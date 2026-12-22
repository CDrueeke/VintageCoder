// SPDX-License-Identifier: GPL-3.0-or-later
//! Codegenerator für Registerwerte als **VCASM-Quelltext** (Konzept `Konzept-Register-Designer.md`, Abschnitt 6): wie der BASIC-Generator eine reine
//! Funktion. Eingabe: Wertmodell ([`RegWrite`]) + CPU-Beschreibung ([`Cpu`], für Bytes und Takte) + Optionen ([`AsmOptions`]); Ausgabe: [`Generated`].
//!
//! Regeln:
//! * Nur die genannten Register werden geschrieben. Ist das ganze Byte bestimmt, steht `lda #%…` / `sta chip.reg`.
//! * Sind nur einzelne Bits bestimmt und lässt sich das Register gefahrlos lesen ([`vc_target::Reg::read_modify_write`]), bleiben die fremden Bits
//!   erhalten: `lda reg` / `and #…` / `ora #…` / `sta reg`. Sonst (Schreibregister, Lesen löscht etwas, Lese- und Schreibwert verschieden) wird ein
//!   Absolutwert geschrieben: unbestimmte Bits bekommen den Standardwert aus den Daten, ohne Standardwert 0, und eine Warnung sagt es.
//! * Die Registernamen `chip.reg` kennt der Assembler als vordefinierte Symbole des Zielsystems, ohne `#include`; wahlweise steht die Hexadresse.
//! * Kommentare tragen die Kennung `designer:` (der Designer darf sie später ersetzen, Entscheidung R4).
//! * Varianten: einzeln · mit Konstanten · Tabelle mit Schleife · Routine mit Label und `rts`. Die Tabellenform und die Routine sind Unterprogramme
//!   (`jsr label`), die Tabellen stehen hinter dem `rts`.
use super::{Access, Generated, Numbers, RegWrite};
use vc_target::{Cpu, Mode};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AsmVariant {
    /// Eine Gruppe aus `lda`/`sta` je Register, an Ort und Stelle
    Single,
    /// Feldwerte als benannte Konstanten (`VIC2_CTRL1_BMM = %00100000`), der Code setzt sie zusammen
    Constants,
    /// Werte und Registeroffsets als Tabellen, eine Schleife je Chip; Unterprogramm
    Table,
    /// Wie `Single`, als Unterprogramm mit Label und `rts`
    Routine,
}

#[derive(Clone, Debug)]
pub struct AsmOptions {
    pub variant: AsmVariant,
    /// Schreibweise der Sofortwerte (Vorgabe Binär); `Decimal`, `Hex` oder `Binary`
    pub numbers: Numbers,
    /// Registernamen (`vic2.ctrl1`) statt Hexadressen
    pub names: bool,
    /// Kommentare mit `designer:` und Registertexte
    pub comments: bool,
    /// Zeile mit Bytes und Takten
    pub cycles: bool,
    /// fremde Bits erhalten (`lda`/`and`/`ora`/`sta`), wo das Register lesbar ist
    pub keep_others: bool,
    /// Label der Routine und Namensanfang der Tabellen
    pub label: String,
    pub allow_locked: bool,
    /// MEGA65: vor VIC-IV-Registern die Schlüsselfolge schreiben
    pub unlock_vic4: bool,
    /// Atari, Aufruf aus BASIC mit `USR`: die Routine holt zuerst die Argumentzahl vom Stack
    pub pla: bool,
}

impl Default for AsmOptions {
    fn default() -> AsmOptions {
        AsmOptions { variant: AsmVariant::Single, numbers: Numbers::Binary, names: true, comments: true, cycles: true, keep_others: true, label: "set_registers".into(), allow_locked: false, unlock_vic4: true, pla: false }
    }
}

/// Eine Anweisung vor dem Formatieren
struct Ins { mn: &'static str, op: String, mode: Mode, comment: String }

fn imm(v: u32, n: Numbers) -> String {
    match n { Numbers::Decimal => v.to_string(), Numbers::Hex => format!("${v:02X}"), Numbers::Binary => format!("%{v:08b}") }
}

fn reg_operand(w: &RegWrite, o: &AsmOptions) -> String { if o.names { w.label.clone() } else if w.addr < 0x100 { format!("${:02X}", w.addr) } else { format!("${:04X}", w.addr) } }
fn mode_of(addr: u16) -> Mode { if addr < 0x100 { Mode::Zp } else { Mode::Abs } }
fn reg_comment(w: &RegWrite) -> String { if w.doc.is_empty() { format!("${:04X}", w.addr) } else { format!("${:04X} {}", w.addr, w.doc) } }

fn fields_text(w: &RegWrite) -> String { w.fields.iter().map(|(n, v)| format!("{n}={v}")).collect::<Vec<_>>().join(" ") }

/// Konstantenname `CHIP_REG[_FELD]`
fn const_name(w: &RegWrite, field: Option<&str>) -> String {
    let (chip, reg) = w.label.split_once('.').unwrap_or((&w.chip, &w.label));
    let mut s = format!("{}_{}", chip.to_ascii_uppercase(), reg.to_ascii_uppercase());
    if let Some(f) = field { s.push('_'); s.push_str(&f.to_ascii_uppercase()); }
    s
}

/// Wie der Wert eines Registers geschrieben wird
enum Plan {
    /// Absolutwert: ganzes Byte steht fest
    Full(u8),
    /// fremde Bits erhalten: Maske, gesetzte Bits
    Merge { mask: u8, set: u8 },
}

fn plan(w: &RegWrite, o: &AsmOptions, warn: &mut Vec<String>) -> Plan {
    let set = w.value & w.mask;
    if w.mask == 0xFF { return Plan::Full(set); }
    if w.rmw && w.access != Access::W && o.keep_others { return Plan::Merge { mask: w.mask, set }; }
    // Absolutwert mit Standardwert (oder 0) für die unbestimmten Bits
    let rest = w.default.unwrap_or(0) & !w.mask;
    if o.keep_others {
        match w.default {
            Some(d) => warn.push(vc_i18n::t!("regcode-asm-rest-default", reg = w.label.as_str(), value = format!("${d:02X}")).to_string()),
            None => warn.push(vc_i18n::t!("regcode-asm-rest-null", reg = w.label.as_str()).to_string()),
        }
    }
    Plan::Full(set | rest)
}

fn pad(code: &str) -> String { format!("        {code:<24}") }

/// Zeile des Ergebnisses: Marke, Anweisung oder fertiger Text (Kommentar, Datenzeile, Leerzeile)
enum Item { Label(String), Ins(Ins), Raw(String) }

fn ins(mn: &'static str, op: impl Into<String>, mode: Mode, comment: impl Into<String>) -> Item { Item::Ins(Ins { mn, op: op.into(), mode, comment: comment.into() }) }

fn render(items: &[Item], o: &AsmOptions) -> Vec<String> {
    items.iter().map(|it| match it {
        Item::Label(l) => format!("{l}:"),
        Item::Raw(t) => t.clone(),
        Item::Ins(x) => {
            let code = if x.op.is_empty() { x.mn.to_string() } else { format!("{} {}", x.mn, x.op) };
            if o.comments && !x.comment.is_empty() { format!("{}; {}", pad(&code), x.comment) } else { format!("        {code}") }
        }
    }).collect()
}

/// Bytes und Takte der Anweisungen nach der CPU-Beschreibung (kleinste Taktzahl, ohne Seitenübergang)
fn cost(cpu: &Cpu, items: &[Item]) -> (u32, u32) {
    items.iter().fold((0, 0), |(b, c), it| match it {
        Item::Ins(x) => match cpu.lookup(&x.mn.to_ascii_uppercase(), x.mode) { Some(op) => (b + op.bytes as u32, c + op.cycles as u32), None => (b, c) },
        _ => (b, c),
    })
}

/// Anweisungen für ein Register in der Form `lda`/`and`/`ora`/`sta`
fn code_for(w: &RegWrite, o: &AsmOptions, consts: bool, warn: &mut Vec<String>) -> Vec<Item> {
    let r = reg_operand(w, o);
    let m = mode_of(w.addr);
    let tag = if w.fields.is_empty() { format!("designer: {} = {}", w.label, w.value & w.mask) } else { format!("designer: {}", fields_text(w)) };
    // Wert aus den Konstanten der Felder, deren Wert nicht 0 ist (nur in der Konstantenform und nur, wenn das Ergebnis die Felder allein sind)
    let from_consts = |value: u8| -> String {
        let parts: Vec<String> = w.fields.iter().filter(|(_, v)| *v != 0).map(|(n, _)| const_name(w, Some(n))).collect();
        if consts && !parts.is_empty() && value == w.value & w.mask { parts.join(" | ") } else { imm(value as u32, o.numbers) }
    };
    match plan(w, o, warn) {
        Plan::Full(v) => {
            let operand = if consts && w.mask == 0xFF && w.fields.is_empty() { const_name(w, None) } else if consts && w.mask == 0xFF { from_consts(v) } else { imm(v as u32, o.numbers) };
            vec![ins("lda", format!("#{operand}"), Mode::Imm, tag), ins("sta", r, m, reg_comment(w))]
        }
        Plan::Merge { mask, set } => {
            let clr = mask & !w.value;
            let mut v = vec![ins("lda", r.clone(), m, tag)];
            if clr != 0 {
                let op = if consts { format!("#~{} & $FF", const_mask_name(w)) } else { format!("#{}", imm((0xFFu8 ^ mask) as u32, o.numbers)) };
                v.push(ins("and", op, Mode::Imm, ""));
            }
            if set != 0 { v.push(ins("ora", format!("#{}", from_consts(set)), Mode::Imm, "")); }
            v.push(ins("sta", r, m, reg_comment(w)));
            v
        }
    }
}

fn const_mask_name(w: &RegWrite) -> String { format!("{}_MASK", const_name(w, None)) }

/// Konstantenzeilen für ein Register (mit Feldern: je Feld eine und die Maske; sonst ein Wert)
fn const_lines(w: &RegWrite, o: &AsmOptions, out: &mut Vec<Item>) {
    let cm = |text: String| if o.comments && !text.is_empty() { format!("   ; {text}") } else { String::new() };
    if w.fields.is_empty() {
        out.push(Item::Raw(format!("{} = {}{}", const_name(w, None), imm((w.value & w.mask) as u32, o.numbers), cm(format!("designer: {}", reg_comment(w))))));
        return;
    }
    for ((n, v), (lo, width)) in w.fields.iter().zip(&w.pos) {
        let positioned = (*v << lo) & (((1u32 << width) - 1) << lo);
        out.push(Item::Raw(format!("{} = {}{}", const_name(w, Some(n)), imm(positioned, o.numbers), cm(format!("designer: {n}={v}")))));
    }
    if w.mask != 0xFF { out.push(Item::Raw(format!("{} = {}{}", const_mask_name(w), imm(w.mask as u32, o.numbers), cm(format!("designer: {}", w.label))))); }
}

/// Assembler-Zeilen für die Registerwerte `ws` (in der gegebenen Reihenfolge)
pub fn generate_asm(ws: &[RegWrite], cpu: &Cpu, o: &AsmOptions) -> Generated {
    let mut g = Generated::default();
    let mut active: Vec<&RegWrite> = vec![];
    for w in ws {
        if let Some(why) = &w.lock {
            if !o.allow_locked { g.locked.push((w.label.clone(), why.clone())); continue; }
            g.warnings.push(vc_i18n::t!("regcode-asm-locked", reg = w.label.as_str(), why = why.as_str()).to_string());
        }
        if w.access == Access::R { g.warnings.push(vc_i18n::t!("regcode-asm-read-only", reg = w.label.as_str()).to_string()); continue; }
        if w.mask == 0 { continue; }
        for n in &w.notes { g.warnings.push(format!("{}: {n}", w.label)); }
        active.push(w);
    }
    if active.is_empty() { return g; }
    let mut items: Vec<Item> = vec![];
    let (mut data_bytes, mut extra_cycles) = (0u32, 0u32);
    let unlock = o.unlock_vic4 && super::braucht_vic4(&active);
    // Vorspann (hinter dem Label der Routine): Schlüsselfolge des VIC-IV
    let prolog = |items: &mut Vec<Item>| {
        if o.pla { items.push(ins("pla", "", Mode::Imp, "")); }
        if !unlock { return; }
        let key = if o.names { "vic4.key".to_string() } else { format!("${:04X}", super::VIC4_KEY) };
        for k in super::VIC4_KNOCK {
            items.push(ins("lda", format!("#${k:02X}"), Mode::Imm, "designer: VIC-IV"));
            items.push(ins("sta", key.clone(), Mode::Abs, ""));
        }
    };
    match o.variant {
        AsmVariant::Single | AsmVariant::Constants | AsmVariant::Routine => {
            let consts = o.variant == AsmVariant::Constants;
            if consts { for w in &active { const_lines(w, o, &mut items); } items.push(Item::Raw(String::new())); }
            if o.variant == AsmVariant::Routine { items.push(Item::Label(o.label.clone())); }
            prolog(&mut items);
            for w in &active { items.extend(code_for(w, o, consts, &mut g.warnings)); }
            if o.variant == AsmVariant::Routine { items.push(ins("rts", "", Mode::Imp, "")); }
        }
        AsmVariant::Table => { table(&active, cpu, o, &mut g, &mut items, &mut data_bytes, &mut extra_cycles); let mut vor = vec![]; prolog(&mut vor); items.splice(1..1, vor); }
    }
    let (b, c) = cost(cpu, &items);
    g.bytes = b + data_bytes; g.cycles = c + extra_cycles;
    let mut lines = render(&items, o);
    if o.cycles && o.comments { lines.push(format!("; designer: {}", vc_i18n::t!("regcode-asm-size", bytes = g.bytes as i64, cycles = g.cycles as i64))); }
    g.lines = lines;
    g
}

/// Tabellenform: je Chip eine Schleife `lda werte,x` / `ldy offsets,x` / `sta basis,y`; Register, deren fremde Bits erhalten bleiben, einzeln
/// dahinter. Die Tabellen stehen hinter dem `rts`.
fn table(active: &[&RegWrite], cpu: &Cpu, o: &AsmOptions, g: &mut Generated, items: &mut Vec<Item>, data_bytes: &mut u32, extra_cycles: &mut u32) {
    let mut chips: Vec<&str> = vec![];
    for w in active { if !chips.contains(&w.chip.as_str()) { chips.push(&w.chip); } }
    let mut rest: Vec<&RegWrite> = vec![];
    let mut data: Vec<Item> = vec![];
    let mut loops: Vec<(&str, Vec<(&RegWrite, u8)>)> = vec![];
    for chip in &chips {
        let mut entries: Vec<(&RegWrite, u8)> = vec![];
        for w in active.iter().filter(|w| w.chip == *chip) {
            let mut sink = vec![];
            match plan(w, o, &mut sink) {
                Plan::Full(v) if w.addr >= w.base && w.addr - w.base < 256 => { g.warnings.extend(sink); entries.push((*w, v)); }
                _ => rest.push(*w),
            }
        }
        if !entries.is_empty() { loops.push((*chip, entries)); }
    }
    let many = loops.len() > 1;
    items.push(Item::Label(o.label.clone()));
    let at = |m: &str, md: Mode| cpu.lookup(m, md).map(|op| op.cycles as u32).unwrap_or(0);
    for (chip, entries) in &loops {
        let n = entries.len() as u32;
        let stem = if many { format!("{}_{}", o.label, chip) } else { o.label.clone() };
        let (offs, vals) = (format!("{stem}_offsets"), format!("{stem}_values"));
        let base = entries[0].0;
        let base_op = if o.names && !base.base_label.is_empty() { base.base_label.clone() } else { format!("${:04X}", base.base) };
        let names = entries.iter().map(|(w, _)| w.label.rsplit('.').next().unwrap_or(&w.label).to_string()).collect::<Vec<_>>().join(" ");
        items.push(ins("ldx", "#0", Mode::Imm, format!("designer: {chip}")));
        items.push(Item::Label(format!("{stem}_loop")));
        items.push(ins("lda", format!("{vals},x"), Mode::Abx, ""));
        items.push(ins("ldy", format!("{offs},x"), Mode::Abx, ""));
        items.push(ins("sta", format!("{base_op},y"), Mode::Aby, ""));
        items.push(ins("inx", "", Mode::Imp, ""));
        items.push(ins("cpx", format!("#{n}"), Mode::Imm, ""));
        items.push(ins("bne", format!("{stem}_loop"), Mode::Rel, ""));
        // Eine Runde steht schon in der Anweisungsliste; es fehlen die weiteren n-1 Runden und die n-1 genommenen Sprünge
        let per_pass = at("LDA", Mode::Abx) + at("LDY", Mode::Abx) + at("STA", Mode::Aby) + at("INX", Mode::Imp) + at("CPX", Mode::Imm) + at("BNE", Mode::Rel);
        *extra_cycles += (n - 1) * per_pass + (n - 1);
        if o.comments { data.push(Item::Raw(format!("; designer: {chip}: {names}"))); }
        data.push(Item::Label(offs));
        data.push(Item::Raw(format!("        .byte {}", entries.iter().map(|(w, _)| format!("${:02X}", w.addr - w.base)).collect::<Vec<_>>().join(", "))));
        data.push(Item::Label(vals));
        data.push(Item::Raw(format!("        .byte {}", entries.iter().map(|(_, v)| imm(*v as u32, o.numbers)).collect::<Vec<_>>().join(", "))));
        *data_bytes += 2 * n;
    }
    for w in &rest { items.extend(code_for(w, o, false, &mut g.warnings)); }
    items.push(ins("rts", "", Mode::Imp, ""));
    items.extend(data);
}
