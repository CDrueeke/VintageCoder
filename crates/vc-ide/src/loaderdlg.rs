// SPDX-License-Identifier: GPL-3.0-or-later
//! DATA-Loader für Export-Dialog und Hover (Konzept „DATA-Loader“, Schritt S3): Verfügbarkeit, erzeugter Text zum Kopieren, Zeile zum
//! Einbinden, Testprogramm und die Belegung (Ziel, Schutzgrenze, freier Speicher, Zuwachs, Ladezeit). Rechnet mit demselben Planer und
//! Erzeuger wie der Build ([`vc_basic::loader`]); nichts wird geschrieben.
use std::path::Path;
use vc_basic::loader::{self, Mode, Options, Report, SystemData, Use};
use vc_core::Diagnostic;

/// Ein Medium des Projekts, so wie der Dialog es gerade hält
pub struct Medium<'a> {
    pub root: &'a Path,
    pub data: &'a Path,
    /// Pfad der Mediendatei im Projekt
    pub rel: &'a str,
    /// Inhalt (auch ungespeichert)
    pub text: &'a str,
}

/// Zielsystem, für das der Loader gilt: das der Zieldatei laut Projektdatei, sonst das des Projekts, sonst das des Medienprofils
pub fn system_for(m: &Medium, target_rel: Option<&str>) -> String {
    let pf = crate::projfile::find(m.root).and_then(|f| crate::projfile::ProjectFile::load(&f).ok());
    if let Some(s) = pf.as_ref().and_then(|p| p.target_of(target_rel.unwrap_or(m.rel))) { return vc_target::canonical_id(&s).to_string(); }
    vc_media::parse_media(m.text).ok().and_then(|a| vc_media::load_profiles(m.data).ok().and_then(|ps| vc_media::profile(&ps, &a.profile).ok().map(|p| p.target.clone()))).filter(|s| !s.is_empty()).unwrap_or_else(|| "c64".into())
}

/// Dialekt und Speicherlage des Ziels
struct Target { id: String, tgt: vc_target::Target, dialect: String }

fn target(m: &Medium, target_rel: Option<&str>) -> Result<Target, String> {
    let id = system_for(m, target_rel);
    let mut tgt = vc_target::load_target(m.data, &id)?;
    tgt.apply_memory(vc_target::project_memory(m.root, &id).as_deref())?;
    let pf = crate::projfile::find(m.root).and_then(|f| crate::projfile::ProjectFile::load(&f).ok());
    let dialect = target_rel.and_then(|r| pf.as_ref().and_then(|p| p.dialect_of(r))).or_else(|| tgt.basic_dialect.clone()).unwrap_or_else(|| "cbm_v2".into());
    Ok(Target { id, tgt, dialect })
}

/// Lieferant und Zahlen: `Err` nennt den Grund, warum es für das Medium auf diesem System keinen Loader gibt
fn check(m: &Medium, t: &Target) -> Result<(loader::Source, SystemData), String> {
    let data = crate::basicmedia::loader_data(m.data, &t.tgt, &t.dialect)?;
    let machine = crate::basicmedia::loader_machine(&t.id, &t.dialect, &t.tgt);
    let kind = vc_media::parse_media(m.text).ok().and_then(|a| vc_media::load_profiles(m.data).ok().and_then(|ps| vc_media::profile(&ps, &a.profile).ok().and_then(|p| crate::basicmedia::loader_kind(&a, p).map(String::from))));
    let why = loader::unavailable(&machine, data.as_ref(), kind.as_deref()).map(|u| match u {
        loader::Unavailable::System => vc_i18n::t!("diag-basic-b198-loader-system", system = t.id.as_str()).to_string(),
        loader::Unavailable::Dialect => vc_i18n::t!("diag-basic-b198-loader-dialect", dialect = t.dialect.as_str()).to_string(),
        loader::Unavailable::Kind => vc_i18n::t!("diag-basic-b198-loader-kind", system = t.id.as_str()).to_string(),
        loader::Unavailable::Vic20Charset => vc_i18n::t!("diag-basic-b198-loader-vic20-charset").to_string(),
    });
    if let Some(w) = why { return Err(w); }
    let source = crate::basicmedia::source_from_text(m.root, m.data, m.rel, m.text, &t.id)?;
    Ok((source, data.expect("checked")))
}

/// Warum der Schalter „Loader mitliefern“ gesperrt ist (`None`: er geht)
pub fn unavailable(m: &Medium, target_rel: Option<&str>) -> Option<String> {
    match target(m, target_rel) { Ok(t) => check(m, &t).err(), Err(e) => Some(e) }
}

/// Text für den Planer: Fehler in Klartext
fn planned(source: &loader::Source, rel: &str, o: &Options, d: &SystemData) -> Result<loader::Plan, String> {
    let u = Use { path: rel.to_string(), options: o.clone(), source: source.clone() };
    loader::plan(std::slice::from_ref(&u), d).map_err(|(_, e)| plan_error(e))
}

fn plan_error(e: loader::PlanError) -> String {
    use loader::PlanError as E;
    match e {
        E::NameTwice { name } => vc_i18n::t!("diag-basic-b199-loader-name-twice", name = name.as_str()),
        E::Address { name, addr } => vc_i18n::t!("diag-basic-b199-loader-address", name = name.as_str(), addr = format!("{addr:04X}")),
        E::ScreenAt { name } => vc_i18n::t!("diag-basic-b199-loader-screen-at", name = name.as_str()),
        E::NoSpace { name, bytes } => vc_i18n::t!("diag-basic-b199-loader-no-space", name = name.as_str(), bytes = bytes),
        E::TooManySprites => vc_i18n::t!("diag-basic-b199-loader-sprites"),
        E::TooManyPmg => vc_i18n::t!("diag-basic-b199-loader-pmg"),
        E::Song { name, reason } => vc_i18n::t!("diag-basic-b199-loader-song", name = name.as_str(), reason = reason.as_str()),
    }.to_string()
}

/// Loader zum Kopieren in den Quelltext: `END`, Loader, DATA mit Marke (ohne `#include`); `label`: Name hinter `load_` (leer: Name des Mediums)
pub fn copy_text(m: &Medium, target_rel: Option<&str>, label: &str, o: &Options) -> Result<String, String> {
    let t = target(m, target_rel)?;
    let (mut source, d) = check(m, &t)?;
    if !label.trim().is_empty() {
        if !label.trim().chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') { return Err(vc_i18n::t!("media-name-nur-buchstaben-ziffern-und").to_string()); }
        source.name = label.trim().to_string();
    }
    Ok(loader::generate(&planned(&source, m.rel, o, &d)?, Mode::Copy))
}

/// Die Zeile zum Einbinden in `target_rel` (Pfad relativ zur Zieldatei) und der Aufruf dazu
pub fn include_line(m: &Medium, target_rel: &str, o: &Options) -> Result<(String, String), String> {
    let name = vc_media::parse_media(m.text)?.name.replace('-', "_").to_ascii_lowercase();
    let mut line = format!("#include \"{}\" loader", relative(target_rel, m.rel));
    if let Some(a) = o.at { line.push_str(&format!(" at=${a:04X}")); }
    if !o.activate { line.push_str(" noactivate"); }
    Ok((line, format!("GOSUB @load_{name}")))
}

/// Pfad von der Datei `from` (Projektpfad) zur Datei `to`, mit `/` getrennt
pub fn relative(from: &str, to: &str) -> String {
    let a: Vec<&str> = from.split('/').collect();
    let a = &a[..a.len().saturating_sub(1)];
    let b: Vec<&str> = to.split('/').collect();
    let mut i = 0;
    while i < a.len() && i + 1 < b.len() && a[i] == b[i] { i += 1; }
    std::iter::repeat("..").take(a.len() - i).chain(b[i..].iter().copied()).collect::<Vec<_>>().join("/")
}

/// Kleines Programm zum Ausprobieren (für „Im Emulator testen“): Aufruf, Meldung, Endlosschleife (das Bild bleibt stehen)
pub fn test_program(m: &Medium, program_rel: &str, o: &Options) -> Result<String, String> {
    let (line, call) = include_line(m, program_rel, o)?;
    let show = if o.activate { String::new() } else { format!("{}\n", call.replace("@load_", "@show_")) };
    Ok(format!("{call}\n{show}@warte: GOTO @warte\n{line}\n"))
}

/// Belegung eines Programms mit diesem Loader
#[derive(Debug, Clone, Default)]
pub struct Occupancy {
    pub report: Report,
    /// ohne das Programm der Zieldatei gerechnet (es gibt keins, oder es lässt sich so nicht übersetzen)
    pub estimated: bool,
    /// Warnungen (`B200`, `B201`) in Klartext
    pub warnings: Vec<String>,
}

/// Rechnet das Programm `text` der Datei `target_rel` mit dem Loader. Vorhandene Loader-Zeilen desselben Mediums werden ersetzt.
pub fn occupancy(m: &Medium, target_rel: Option<&str>, text: Option<&str>, o: &Options) -> Result<Occupancy, String> {
    let t = target(m, target_rel)?;
    let (source, d) = check(m, &t)?;
    planned(&source, m.rel, o, &d)?;
    let at = target_rel.map(str::to_string).unwrap_or_else(|| "loader.bas".into());
    let (line, _) = include_line(m, &at, o)?;
    let abs = m.root.join(&at);
    let atari = vc_basic::dialect_family(m.data, &t.dialect)? == "atari";
    let same = |l: &str| {
        matches!(loader::parse_directive(l), loader::Tail::Loader(_)) && vc_basic::include_directive(l).map_or(false, |p| {
            normalized(&abs.parent().unwrap_or(m.root).join(p)) == normalized(&m.root.join(m.rel))
        })
    };
    let own: Option<String> = text.map(|x| x.lines().filter(|l| !same(l)).map(|l| format!("{l}\n")).collect());
    let run = |program: &str| -> Result<(Option<Report>, Vec<Diagnostic>), String> {
        let src = format!("{program}{line}\n");
        let mut hooks = crate::basicmedia::hooks(m.root, m.data, &t.id);
        // das Medium, wie es gerade im Editor steht
        let (me, inner, data, media_text, sys, root) = (normalized(&m.root.join(m.rel)), hooks.loader.clone(), m.data.to_path_buf(), m.text.to_string(), t.id.clone(), m.root.to_path_buf());
        let rel = m.rel.to_string();
        hooks.loader = Some(std::sync::Arc::new(move |p: &Path| {
            if normalized(p) == me { crate::basicmedia::source_from_text(&root, &data, &rel, &media_text, &sys) } else { match &inner { Some(f) => f(p), None => Err(String::new()) } }
        }));
        let text = |ds: Vec<Diagnostic>| ds.iter().map(|d| d.message.clone()).collect::<Vec<_>>().join("; ");
        let exp = vc_basic::expand_includes_with(&src, &abs.to_string_lossy(), &hooks).map_err(text)?;
        let mut po = vc_basic::PlainOptions::new(abs.to_string_lossy(), if atari { 32767 } else { 63999 });
        let bs = crate::projfile::basic_settings(m.root);
        (po.start, po.step) = (bs.numbering.start, bs.numbering.step);
        po.compact = bs.compact;
        po.strip_rem = bs.strip_rem;
        po.system = Some(t.tgt.system_name().to_string());
        po.media = exp.media.len();
        po.defines = vc_target::project_defines(m.root, &t.id).into_iter().map(|(n, v)| (n, v.to_string())).collect();
        let machine = crate::basicmedia::loader_machine(&t.id, &t.dialect, &t.tgt);
        let prepare = |words, po: &vc_basic::PlainOptions| loader::prepare(&exp.text, &exp.map, &exp.loaders, po, words, &machine, Some(&d)).map_err(text);
        let (report, warnings) = if atari {
            let dialect = vc_basic::atari::AtariDialect::load(m.data, &t.dialect)?;
            let words = dialect.statements.iter().chain(dialect.functions.iter()).map(|(k, _)| k.trim_end_matches(|c| matches!(c, '(' | '#' | '$')).to_ascii_uppercase()).collect();
            let prep = prepare(words, &po)?;
            if prep.has_loaders() { po.media = po.media.max(1); }
            let mut r = vc_basic::compile_plain_atari(&prep.text, &dialect, &po).map_err(text)?;
            (prep.apply_atari(&mut r, &[], &po.file, Some(&d)).map_err(text)?, r.warnings)
        } else {
            let dialect = vc_basic::Dialect::load(m.data, &t.dialect)?;
            let load = t.tgt.basic_load_addr.unwrap_or(dialect.load_addr);
            let prep = prepare(loader::keywords(&dialect), &po)?;
            if prep.has_loaders() { po.media = po.media.max(1); }
            let mut r = vc_basic::compile_plain_cbm(&prep.text, &dialect, &po, load).map_err(text)?;
            (prep.apply(&mut r, load, &[], &po.file, Some(&d)).map_err(text)?, r.warnings)
        };
        Ok((report, warnings))
    };
    // zuerst mit dem Programm der Zieldatei; lässt es sich so nicht übersetzen (Fehler, `#asm`), allein
    let has_asm = own.as_deref().map_or(false, |p| p.lines().any(vc_basic::blob::is_blob_directive));
    if let Some(p) = own.as_deref().filter(|_| !has_asm) {
        if let Ok((Some(report), warnings)) = run(p) { return Ok(Occupancy { report, estimated: false, warnings: loader_warnings(&warnings) }); }
    }
    let (report, warnings) = run("")?;
    let report = report.ok_or_else(|| vc_i18n::t!("diag-basic-b199-loader-lost", name = source.name.as_str()).to_string())?;
    Ok(Occupancy { report, estimated: true, warnings: loader_warnings(&warnings) })
}

fn loader_warnings(w: &[Diagnostic]) -> Vec<String> { w.iter().filter(|d| matches!(d.code, "B200" | "B201" | "B195")).map(|d| d.message.clone()).collect() }

/// Pfad ohne `.` und `..` (ohne Dateizugriff)
fn normalized(p: &Path) -> std::path::PathBuf {
    let mut out = std::path::PathBuf::new();
    for c in p.components() {
        match c { std::path::Component::CurDir => {} std::path::Component::ParentDir => { out.pop(); } x => out.push(x) }
    }
    out
}

/// Zielbereiche als Text (`$0340–$03BF`)
pub fn ranges(r: &Report) -> Vec<String> {
    r.items.iter().flat_map(|i| i.ranges()).collect()
}

/// Hover auf der Zeile `#include "…" loader`: Ziel, Schutz, Zuwachs, Ladezeit, Aufruf. `text`: die ganze Datei `rel`, `line`: ab 0
pub fn hover_card(root: &Path, data: &Path, rel: &str, text: &str, line: usize) -> Option<String> {
    let src = text.lines().nth(line)?;
    let loader::Tail::Loader(o) = loader::parse_directive(src) else { return None };
    let path = vc_basic::include_directive(src)?;
    let abs = normalized(&root.join(rel).parent().unwrap_or(root).join(path));
    let media_rel = vc_core::paths::rel_path(&normalized(root), &abs);
    let head = vc_i18n::t!("basicinfo-loader-titel").to_string();
    let Ok(media_text) = std::fs::read_to_string(&abs) else { return Some(format!("{head}\n\n{}", vc_i18n::t!("media-include-medium-nicht-gefunden", p1 = &media_rel))) };
    let m = Medium { root, data, rel: &media_rel, text: &media_text };
    Some(match occupancy(&m, Some(rel), Some(text), &o) {
        Ok(occ) => {
            let r = &occ.report;
            let protect = r.protect_text().map_or_else(|| vc_i18n::t!("basicinfo-loader-ohne-schutz").to_string(), |p| vc_i18n::t!("basicinfo-loader-schutz", grenze = p).to_string());
            let name = vc_media::parse_media(&media_text).map(|a| a.name.replace('-', "_").to_ascii_lowercase()).unwrap_or_default();
            let ziele = r.items.iter().find(|i| i.name == name).map(|i| i.ranges().join(", ")).unwrap_or_default();
            let body = vc_i18n::t!("basicinfo-loader-text", ziele = &ziele, schutz = &protect, frei = r.free, zuwachs = r.growth, sekunden = (r.load_ms as usize + 500) / 1000, aufruf = format!("GOSUB @load_{name}"));
            let cut = r.charset_cut.map(|n| format!(" {}", vc_i18n::t!("build-loader-zeichen", n = n))).unwrap_or_default();
            let extra = if occ.estimated { format!("{cut} {}", vc_i18n::t!("basicinfo-loader-geschaetzt")) } else { cut };
            format!("{head}\n\n{body}{extra}")
        }
        Err(e) => format!("{head}\n\n{e}"),
    })
}
