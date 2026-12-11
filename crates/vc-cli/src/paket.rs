// SPDX-License-Identifier: GPL-3.0-or-later
//! `vcc pack` und `vcc unpack`: VintageCoder-Paket (`.vcpack`) erzeugen, ansehen, prüfen und entpacken. Prüfungen und Format liegen in
//! `vc_ide::pack` (dieselben wie in der Oberfläche); nichts wird überschrieben, nichts ausgeführt.
use std::io::{BufRead, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use vc_i18n::Arg;
use vc_ide::pack::{self, Befund, Options, Paket};

/// Fremde Angaben aus dem Paket: Steuer- und Richtungszeichen dürfen das Terminal nicht erreichen
fn sicher(s: &str) -> String { s.chars().map(|c| if c.is_control() || matches!(c, '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}') { ' ' } else { c }).collect() }

fn groesse(n: u64) -> String {
    if n < 1024 { format!("{n} B") } else if n < 1 << 20 { format!("{} KB", vc_i18n::num(n as f64 / 1024.0, 1)) } else { format!("{} MB", vc_i18n::num(n as f64 / 1_048_576.0, 1)) }
}

/// Frage im Terminal; `None`: ohne Terminal und ohne `--yes` wird nichts geschrieben
fn bestaetigen(frage: &str, yes: bool) -> Option<bool> {
    if yes { return Some(true); }
    if !std::io::stdin().is_terminal() { return None; }
    eprint!("{frage} "); let _ = std::io::stderr().flush();
    let mut l = String::new(); let _ = std::io::stdin().lock().read_line(&mut l);
    Some(matches!(l.trim().to_lowercase().as_str(), "j" | "ja" | "y" | "yes"))
}

fn befund_text(f: &Befund) -> String {
    let mut ort = format!("{}{}", if f.outside_root { "extern/" } else { "" }, f.file);
    if f.line > 0 { ort = format!("{ort}:{}", f.line); }
    let text = vc_i18n::translate(&format!("paketui-befund-{}", f.kind), &[("ort", Arg::Text(sicher(&ort))), ("von", Arg::Text(sicher(&f.from)))]);
    if f.error { vc_i18n::t!("paket-cli-fehler", text = text) } else { vc_i18n::t!("paket-cli-warnung", text = text) }
}

fn liste(dateien: &[(String, u64)], externe: &[String]) {
    for (f, g) in dateien {
        let marke = if externe.contains(f) { format!("  [{}]", vc_i18n::t!("paketui-extern-marke")) } else { String::new() };
        println!("  {}  {}{marke}", sicher(f), groesse(*g));
    }
}

fn summe(n: usize, bytes: u64) -> String { vc_i18n::t!("paketui-summe", n = n, groesse = groesse(bytes)) }

struct Auftrag { o: Options, projekt: Option<String>, ziel: Option<String>, nur_pruefen: bool, yes: bool, json: bool }

pub fn pack_cmd(args: &[String]) -> ExitCode {
    let (mut vorgabe, mut bauen, mut disketten, mut ohne_disketten, mut ohne_roms, mut reproduzierbar) = ("share".to_string(), false, false, false, false, false);
    let (mut text, mut lizenz, mut bericht, mut ziel, mut sha) = (None::<String>, None::<String>, None::<String>, None::<String>, None::<String>);
    let (mut zeigen, mut pruefen, mut nur_pruefen, mut yes, mut json, mut pos) = (false, false, false, false, false, vec![]);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut wert = |slot: &mut Option<String>| match it.next() { Some(v) => { *slot = Some(v.clone()); true } None => false };
        let ok = match a.as_str() {
            "-o" => wert(&mut ziel),
            "--preset" => { let mut v = None; let ok = wert(&mut v); if let Some(v) = v { vorgabe = v; } ok }
            "--description" => wert(&mut text),
            "--license" => wert(&mut lizenz),
            "--report" => wert(&mut bericht),
            "--sha256" => wert(&mut sha),
            "--build-results" => { bauen = true; true }
            "--include-disks" => { disketten = true; true }
            "--no-disks" => { ohne_disketten = true; true }
            "--no-roms" => { ohne_roms = true; true }
            "--reproducible" => { reproduzierbar = true; true }
            "--check-only" => { nur_pruefen = true; true }
            "--list" => { zeigen = true; true }
            "--verify" => { pruefen = true; true }
            "--yes" | "-y" => { yes = true; true }
            "--json" => { json = true; true }
            s if s.starts_with('-') => return crate::help::unknown_option("pack", s),
            s => { pos.push(s.to_string()); true }
        };
        if !ok { return crate::help::usage_error("pack"); }
    }
    if pos.len() > 1 || (zeigen && pruefen) || (sha.is_some() && !pruefen) { return crate::help::usage_error("pack"); }
    if zeigen || pruefen {
        let Some(datei) = pos.first() else { return crate::help::usage_error("pack") };
        return if zeigen { inhalt(Path::new(datei), json) } else { verify(Path::new(datei), sha.as_deref(), json) };
    }
    let (build, disks, fest) = match vorgabe.as_str() {
        "share" => (false, false, false),
        "report" => (true, false, false),
        "archive" => (true, true, true),
        _ => { crate::err_msg(vc_core::msg!("paket-cli-vorgabe", name = &vorgabe)); return ExitCode::from(2); }
    };
    if bericht.is_some() && vorgabe != "report" { crate::err_msg(vc_core::msg!("paket-cli-bericht-nur-report")); return ExitCode::from(2); }
    let o = Options { build: build || bauen, disks: (disks || disketten) && !ohne_disketten, roms: !ohne_roms, description: text.unwrap_or_default(), license: lizenz.unwrap_or_default(), report: bericht.unwrap_or_default(), reproducible: fest || reproduzierbar };
    erzeugen(Auftrag { o, projekt: pos.pop(), ziel, nur_pruefen, yes, json })
}

/// Projektordner aus einem Ordner oder einer Projektdatei
fn projektordner(p: Option<&str>) -> Result<PathBuf, String> {
    let p = PathBuf::from(p.unwrap_or("."));
    let p = if p.is_file() && p.extension().is_some_and(|e| e == "vcprj") { p.parent().filter(|d| !d.as_os_str().is_empty()).map(Path::to_path_buf).unwrap_or_else(|| ".".into()) } else { p };
    p.canonicalize().map_err(|e| format!("{}: {e}", p.display()))
}

/// Ziel des Pakets: `-o` (Endung wird ergänzt), sonst `<Projektordner>.vcpack` im Arbeitsordner; liegt dieser im Projekt, neben dem Projektordner
fn paketziel(root: &Path, ziel: Option<&str>) -> Result<PathBuf, String> {
    if let Some(z) = ziel {
        let mut z = PathBuf::from(z);
        if !z.extension().is_some_and(|e| e.eq_ignore_ascii_case(pack::ENDUNG)) {
            let mut n = z.file_name().map(|n| n.to_os_string()).unwrap_or_default(); n.push("."); n.push(pack::ENDUNG); z.set_file_name(n);
        }
        return Ok(z);
    }
    let hier = std::env::current_dir().and_then(|d| d.canonicalize()).map_err(|e| e.to_string())?;
    let ordner = if hier.starts_with(root) { root.parent().map(Path::to_path_buf).unwrap_or(hier) } else { hier };
    let name = root.file_name().map(|n| vc_core::projname::nfc(&n.to_string_lossy())).unwrap_or_else(|| "projekt".into());
    Ok(ordner.join(format!("{name}.{}", pack::ENDUNG)))
}

fn erzeugen(a: Auftrag) -> ExitCode {
    let root = match projektordner(a.projekt.as_deref()) { Ok(r) => r, Err(e) => return crate::fail(e) };
    let plan = match pack::plan(&root, &a.o) { Ok(p) => p, Err(e) => return crate::fail(e) };
    let dateien: Vec<(String, u64)> = plan.externals.iter().map(|x| (format!("extern/{}", x.path), x.size)).chain(plan.files.iter().cloned()).collect();
    let externe: Vec<String> = plan.externals.iter().map(|x| format!("extern/{}", x.path)).collect();
    let bytes = dateien.iter().map(|f| f.1).sum::<u64>();
    let fehler = plan.findings.iter().filter(|f| f.error).count();
    let warnungen = plan.findings.len() - fehler;
    let angaben = |path: Option<&Path>| serde_json::json!({ "path": path.map(|p| p.to_string_lossy().into_owned()), "files": dateien.iter().map(|(f, s)| serde_json::json!([f, s])).collect::<Vec<_>>(), "externals": externe, "total": bytes, "findings": plan.findings, "roms": if a.o.roms { plan.roms.0 } else { 0 } });
    // Dateiliste und Prüfliste stehen vor jeder Frage; mit `--json` bleibt die Standardausgabe ein JSON-Objekt
    if !a.json {
        println!("{}", summe(dateien.len(), bytes));
        liste(&dateien, &externe);
        if !plan.project_dir.is_empty() { println!("{}", vc_i18n::t!("paketui-extern-hinweis", ordner = sicher(&plan.project_dir))); }
        if a.o.roms && plan.roms.0 > 0 { println!("{}", vc_i18n::t!("paketui-roms-enthalten")); }
        println!("{}", vc_i18n::t!("paketui-zaehler", w = warnungen, f = fehler));
    }
    for f in &plan.findings { eprintln!("{}", befund_text(f)); }
    if !a.json { println!("{}", vc_i18n::t!("paketui-netz")); }
    if a.nur_pruefen || fehler > 0 {
        if a.json { println!("{}", angaben(None)); }
        if fehler == 0 { return ExitCode::SUCCESS; }
        return crate::fail(vc_i18n::t!("paket-fehler-in-pruefliste"));
    }
    let ziel = match paketziel(&root, a.ziel.as_deref()) { Ok(z) => z, Err(e) => return crate::fail(e) };
    if ziel.symlink_metadata().is_ok() { return crate::fail_msg(vc_core::msg!("paket-cli-vorhanden", path = ziel.display().to_string())); }
    if warnungen > 0 {
        match bestaetigen(&vc_i18n::t!("paket-cli-bestaetigen-warnungen", n = warnungen), a.yes) {
            None => return crate::fail_msg(vc_core::msg!("paket-cli-braucht-yes")),
            Some(false) => { println!("{}", vc_i18n::t!("cli-cancelled")); return ExitCode::SUCCESS; }
            Some(true) => {}
        }
    }
    let m = match pack::write(&root, &ziel, &a.o, warnungen > 0) { Ok(m) => m, Err(e) => return crate::fail(e) };
    if a.json { println!("{}", angaben(Some(&ziel))); } else { println!("{}", vc_i18n::t!("paketui-gespeichert", path = ziel.display().to_string(), n = m.files.len())); }
    if a.o.disks && plan.files.iter().any(|(f, _)| ist_turbodiskette(f)) { crate::note(vc_core::msg!("rechtlich-turbo-export-nachher")); }
    ExitCode::SUCCESS
}

/// Diskette des Anwenders (`turbo/*.atr`): nach dem Packen folgt derselbe Hinweis wie in der Oberfläche
fn ist_turbodiskette(rel: &str) -> bool { rel.to_ascii_lowercase().strip_prefix("turbo/").is_some_and(|r| r.ends_with(".atr") && !r.contains('/')) }

fn angaben_json(p: &Paket) -> serde_json::Value {
    serde_json::json!({ "manifest": p.manifest, "files": p.dateien().iter().map(|(f, s)| serde_json::json!([f, s])).collect::<Vec<_>>(), "externals": p.externe() })
}

/// Angaben und alle Dateien eines geprüften Pakets
fn zeigen(p: &Paket) {
    let m = &p.manifest;
    let zeile = |k: String, v: &str| if !v.is_empty() { println!("{k}: {}", sicher(v)) };
    zeile(vc_i18n::t!("paketui-name"), &m.project.name);
    zeile(vc_i18n::t!("paketui-zielsystem"), &m.project.targets.join(", "));
    zeile(vc_i18n::t!("paketui-erzeugt-mit"), &format!("VintageCoder {}", m.vintagecoder_version));
    zeile(vc_i18n::t!("paketui-erstellt"), &m.created);
    zeile(vc_i18n::t!("paketui-lizenz"), &m.license);
    zeile(vc_i18n::t!("paketui-beschreibung"), &m.description);
    zeile(vc_i18n::t!("paketui-format"), &m.format.to_string());
    zeile(vc_i18n::t!("paketui-kennung"), &m.content_id);
    let dateien = p.dateien();
    println!("{}", summe(dateien.len(), dateien.iter().map(|f| f.1).sum()));
    liste(&dateien, &p.externe());
    let d = &m.project.dir;
    if dateien.iter().any(|(f, _)| { let r = if d.is_empty() { Some(f.as_str()) } else { f.strip_prefix(d.as_str()).and_then(|r| r.strip_prefix('/')) }; r.is_some_and(|r| r.to_ascii_lowercase().starts_with("roms/")) }) {
        println!("{}", vc_i18n::t!("paketui-roms-enthalten"));
    }
}

fn inhalt(datei: &Path, json: bool) -> ExitCode {
    let p = match pack::inspect(datei) { Ok(p) => p, Err(e) => return crate::fail(e) };
    if json { println!("{}", angaben_json(&p)); } else { zeigen(&p); }
    ExitCode::SUCCESS
}

fn verify(datei: &Path, soll: Option<&str>, json: bool) -> ExitCode {
    // Die Prüfsumme wird vor dem Öffnen verglichen, an denselben Bytes, die dann geprüft werden
    let meta = match std::fs::metadata(datei) { Ok(m) => m, Err(e) => return crate::fail(format!("{}: {e}", datei.display())) };
    if !meta.is_file() { return crate::fail(vc_i18n::t!("paket-kein-paket")); }
    if meta.len() > pack::OPEN.package { return crate::fail(vc_i18n::t!("paket-zu-gross")); }
    let bytes = match std::fs::read(datei) { Ok(b) => b, Err(e) => return crate::fail(format!("{}: {e}", datei.display())) };
    let ist = vc_emu::install::sha256_hex(&bytes);
    if let Some(s) = soll { if !s.trim().eq_ignore_ascii_case(&ist) { return crate::fail_msg(vc_core::msg!("paket-cli-sha-falsch", soll = sicher(s.trim()), ist = &ist)); } }
    let p = match pack::pruefen(&bytes, &pack::OPEN) { Ok(p) => p, Err(e) => return crate::fail(e) };
    if json { println!("{}", serde_json::json!({ "ok": true, "sha256": ist, "contentId": p.manifest.content_id, "files": p.manifest.files.len() })); }
    else {
        println!("{}", vc_i18n::t!("paket-cli-gueltig", path = datei.display().to_string(), n = p.manifest.files.len(), id = sicher(&p.manifest.content_id)));
        println!("SHA-256: {ist}");
    }
    ExitCode::SUCCESS
}

pub fn unpack_cmd(args: &[String]) -> ExitCode {
    let (mut yes, mut json, mut pos) = (false, false, vec![]);
    for a in args {
        match a.as_str() {
            "--yes" | "-y" => yes = true,
            "--json" => json = true,
            s if s.starts_with('-') => return crate::help::unknown_option("unpack", s),
            s => pos.push(s.to_string()),
        }
    }
    if pos.is_empty() || pos.len() > 2 { return crate::help::usage_error("unpack"); }
    let p = match pack::inspect(Path::new(&pos[0])) { Ok(p) => p, Err(e) => return crate::fail(e) };
    let hier = match std::env::current_dir() { Ok(d) => d, Err(e) => return crate::fail(e) };
    let (eltern, name) = match pos.get(1) {
        Some(z) => {
            let z = hier.join(z);
            // `..` am Ende hat keinen Namen: dann gibt es keinen neuen Ordner
            let (Some(e), Some(n)) = (z.parent(), z.file_name().and_then(|n| n.to_str())) else { return crate::help::usage_error("unpack") };
            (e.to_path_buf(), n.to_string())
        }
        None => { let n = p.freier_name(&hier).0; (hier, n) }
    };
    if let Some(e) = pack::ziel_problem(&p, &eltern, &name) { return crate::fail(e); }
    if !json {
        zeigen(&p);
        println!("{}", vc_i18n::t!("paketui-nichts-ausgefuehrt"));
        if !p.manifest.project.dir.is_empty() { println!("{}", vc_i18n::t!("paketui-extern-namen", ordner = sicher(&p.manifest.project.dir))); }
    }
    match bestaetigen(&vc_i18n::t!("paket-cli-entpacken-frage", path = eltern.join(&name).display().to_string()), yes) {
        None => return crate::fail_msg(vc_core::msg!("paket-cli-braucht-yes")),
        Some(false) => { println!("{}", vc_i18n::t!("cli-cancelled")); return ExitCode::SUCCESS; }
        Some(true) => {}
    }
    match pack::extract(&p, &eltern, &name) {
        Ok(projekt) => {
            if json { let mut v = angaben_json(&p); v["path"] = serde_json::json!(projekt.to_string_lossy()); println!("{v}"); }
            else { println!("{}", vc_i18n::t!("paketui-entpackt", path = projekt.display().to_string())); }
            ExitCode::SUCCESS
        }
        Err(e) => crate::fail(e),
    }
}
