// SPDX-License-Identifier: GPL-3.0-or-later
//! Wirkungstexte der Befehlsreferenz. `data/cpus/opdoc.json` nennt je Befehl Flags, Zugriff, Register und Beispiel, die Texte dazu stehen im
//! Katalog `opdoc.ftl`. Daraus entstehen die erzeugten Hilfeseiten `asm-op-*` und der Wirkungstext der Hilfe zum Wort (F1).
use serde_json::Value;
use std::path::Path;
use vc_i18n::{translate, Arg};

/// Gruppe eines Befehls in `opdoc.json`
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Gruppe { Official, Undocumented, M65, Q }

impl Gruppe {
    pub const ALLE: [Gruppe; 4] = [Gruppe::Official, Gruppe::Undocumented, Gruppe::M65, Gruppe::Q];
    pub fn schluessel(self) -> &'static str { match self { Gruppe::Official => "official", Gruppe::Undocumented => "undocumented", Gruppe::M65 => "m65", Gruppe::Q => "q" } }
}

/// Die eingelesene Datei `data/cpus/opdoc.json`
pub struct OpDoc(Value);

/// Wirkungstext eines Befehls: `wirkung` steht über der Tabelle der Formen, `einzelheiten` darunter
pub struct Eintrag { pub wirkung: String, pub einzelheiten: String }

impl OpDoc {
    pub fn laden(data: &Path) -> Result<OpDoc, String> {
        let pfad = data.join("cpus/opdoc.json");
        let text = std::fs::read_to_string(&pfad).map_err(|e| format!("{}: {e}", pfad.display()))?;
        serde_json::from_str(&text).map(OpDoc).map_err(|e| format!("{}: {e}", pfad.display()))
    }

    /// Die Rohangaben eines Befehls (für Tests)
    pub fn roh(&self, g: Gruppe, mn: &str) -> Option<&Value> { self.0[g.schluessel()].get(mn) }
    /// Alle Befehle einer Gruppe mit ihren Rohangaben
    pub fn namen(&self, g: Gruppe) -> impl Iterator<Item = (&String, &Value)> { self.0[g.schluessel()].as_object().into_iter().flatten() }

    /// Texte zu `mn` in der aktuellen Sprache. `m65` = Seite des 45GS02: dort gelten `flags45` und `note45`, die NMOS-Hinweise (`note`) und das
    /// Beispiel der 6502-Familie entfallen (ein Verweis ersetzt sie).
    pub fn eintrag(&self, g: Gruppe, mn: &str, m65: bool) -> Option<Eintrag> {
        // Auf der Seite des 45GS02 stehen die gemeinsamen Befehle mit dem Text der 6502-Familie
        let e = self.roh(g, mn).or_else(|| if g == Gruppe::M65 { self.roh(Gruppe::Official, mn) } else { None })?;
        let gemeinsam = g == Gruppe::M65 && self.roh(Gruppe::M65, mn).is_none();
        let basis = basis_schluessel(if gemeinsam { Gruppe::Official } else { g }, mn, e);
        let text = |teil: &str| {
            let args = text_args(e);
            translate(&format!("opdoc-{basis}-{teil}"), &args)
        };
        let mut d = String::new();
        let flags = if m65 { e["flags45"].as_str().or(e["flags"].as_str()) } else { e["flags"].as_str() }.unwrap_or("");
        let fl: Vec<String> = flag_paare(flags).map(|(f, code)| format!("{f}: {}", translate(&format!("opdoc-flag-{code}"), &[]))).collect();
        let fl = if fl.is_empty() { translate("opdoc-label-none", &[]) } else { fl.join("; ") };
        d.push_str(&format!("**{}** {fl}\n", translate("opdoc-label-flags", &[])));
        if !gemeinsam {
            if let Some(a) = e["access"].as_str() {
                let mut z = translate(&format!("opdoc-access-{a}"), &[]);
                let reg = |k: &str| e[k].as_str().map(|s| s.split_whitespace().map(|r| if r == "M" { translate("opdoc-label-operand", &[]) } else { r.to_string() }).collect::<Vec<_>>().join(", ")).filter(|s| !s.is_empty());
                let mut teile = vec![];
                if let Some(r) = reg("reads") { teile.push(format!("{} {r}", translate("opdoc-label-reads", &[]))); }
                if let Some(w) = reg("writes") { teile.push(format!("{} {w}", translate("opdoc-label-writes", &[]))); }
                if !teile.is_empty() { z.push_str(&format!(" ({})", teile.join("; "))); }
                d.push_str(&format!("\n**{}** {z}\n", translate("opdoc-label-access", &[])));
            }
        }
        if !m65 && e["note"].as_bool() == Some(true) { d.push_str(&format!("\n{}\n", text("note"))); }
        if m65 && e["note45"].as_bool() == Some(true) { d.push_str(&format!("\n{}\n", text("note45"))); }
        if gemeinsam { d.push_str(&format!("\n{}\n", translate("opdoc-label-see-6502", &[]))); }
        else if let Some(code) = e["code"].as_array() {
            d.push_str(&format!("\n**{}** {}\n\n```asm\n", translate("opdoc-label-example", &[]), text("caption")));
            for l in code {
                let l = l.as_str().unwrap_or_default();
                if !l.ends_with(':') { d.push_str("        "); }
                d.push_str(l);
                d.push('\n');
            }
            d.push_str("```\n");
        }
        Some(Eintrag { wirkung: text("effect"), einzelheiten: d })
    }
}

/// Schlüsselstamm eines Befehls: `opdoc-<stamm>-…`
pub fn basis_schluessel(g: Gruppe, mn: &str, e: &Value) -> String {
    if let Some(t) = e["text"].as_str() { return t.to_string(); }
    let mn = mn.to_ascii_lowercase();
    if g == Gruppe::Undocumented { format!("u-{mn}") } else { mn }
}

fn text_args(e: &Value) -> Vec<(&'static str, Arg)> {
    let mut a = vec![];
    if let Some(b) = e["bit"].as_u64() { a.push(("bit", Arg::from(b.to_string()))); }
    if let Some(s) = e["short"].as_str() { a.push(("short", Arg::from(s.to_string()))); }
    a
}

/// `"N:sign Z:zero"` in Paare (Flag, Code der Erklärung)
pub fn flag_paare(flags: &str) -> impl Iterator<Item = (&str, &str)> { flags.split_whitespace().filter_map(|p| p.split_once(':')) }
