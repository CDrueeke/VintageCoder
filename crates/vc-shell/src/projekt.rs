// SPDX-License-Identifier: GPL-3.0-or-later
//! Bereich „Projekt“ (P2): Projektdatei lesen und die Felder der Seiten Übersicht, Allgemein und Ziele ändern. Alle Regeln (Prüfung, Speichern) kommen aus `vc_ide::projfile`;
//! hier liegt nur das Anzeige-DTO und die gebündelte Änderung. Gespeichert wird sofort (kein Entwurfszustand), eine ungültige Änderung bleibt ungespeichert und wird gemeldet.
use serde_json::{json, Value};
use std::path::Path;
use vc_ide::projfile::{self, find, DiskEntry, DiskSpec, ProjectFile};

fn laden(root: &Path) -> Result<(std::path::PathBuf, ProjectFile), String> {
    let f = find(root).ok_or_else(|| vc_i18n::t!("turbo-keine-projektdatei", path = root.display().to_string()))?;
    let pf = ProjectFile::load(&f)?; Ok((f, pf))
}
/// Normen eines Zielsystems (`pal`, `ntsc` …) aus den Systemdaten; leer, wenn das System keine Varianten kennt
fn varianten(data: &Path, system: &str) -> Vec<String> {
    let f = data.join("targets").join(format!("{system}.target.json"));
    let Ok(t) = std::fs::read_to_string(f) else { return vec![] };
    let Ok(v) = serde_json::from_str::<Value>(&t) else { return vec![] };
    v["variants"].as_object().map(|o| o.keys().cloned().collect()).unwrap_or_default()
}

/// Zielsystem eines Eintrags der Projektdatei (die alte Kennung `c16` ist `plus4`)
fn system_von(t: &vc_ide::projfile::TargetDef) -> String { vc_target::canonical_id(if t.system.is_empty() { &t.id } else { &t.system }).to_string() }

/// Gewählte Speicherstufe und die wählbaren Stufen (`{id,label}`) eines Eintrags; leer bei Systemen ohne Stufen
fn speicher(root: &Path, data: &Path, t: &vc_ide::projfile::TargetDef) -> (String, Vec<Value>) {
    let alt = if t.system.is_empty() { &t.id } else { &t.system };
    let Ok(mut tg) = vc_target::load_target(data, alt) else { return Default::default() };
    // eine unbekannte Angabe in der Datei zeigt die Vorgabe (der Build meldet sie)
    let _ = tg.apply_memory(vc_target::project_memory(root, &t.id).as_deref());
    let stufen = crate::neuprojekt::speicherstufen(data, &tg.id).into_iter().map(|(id, label)| json!({ "id": id, "label": label })).collect();
    (tg.memory_config().map(|m| m.id.clone()).unwrap_or_default(), stufen)
}

/// Speicherstufe des Ziels `id` setzen. Ein altes `c16`-Ziel bleibt unverändert, solange sich die Stufe nicht ändert; erst dann wird daraus
/// `plus4` mit Speicherangabe (die Kennung des Ziels wandert in Quellgruppen und Ordnern mit, wenn `plus4` noch frei ist).
fn speicher_setzen(root: &Path, data: &Path, pf: &mut ProjectFile, id: &str, stufe: &str) -> Result<(), String> {
    let i = pf.targets.iter().position(|t| t.id == id).ok_or_else(|| vc_i18n::t!("projekt-ziel-unbekannt", id = id).to_string())?;
    let sys = system_von(&pf.targets[i]);
    if !crate::neuprojekt::speicherstufen(data, &sys).iter().any(|x| x.0 == stufe) { return Err(vc_i18n::t!("projekt-speicher-unbekannt", v = stufe).to_string()) }
    if speicher(root, data, &pf.targets[i]).0 == stufe { return Ok(()) }
    let alt = if pf.targets[i].system.is_empty() { pf.targets[i].id.clone() } else { pf.targets[i].system.clone() };
    if alt == "c16" {
        pf.targets[i].system = "plus4".into();
        if pf.targets[i].id == "c16" && !pf.targets.iter().any(|t| t.id == "plus4") {
            pf.targets[i].id = "plus4".into();
            for liste in pf.sources.iter_mut().map(|s| &mut s.targets).chain(pf.folders.iter_mut().map(|f| &mut f.targets)) {
                for x in liste.iter_mut().filter(|x| *x == "c16") { *x = "plus4".into(); }
            }
        }
    }
    pf.targets[i].extra.insert("memory".into(), json!(stufe));
    Ok(())
}

/// Art einer Datei unter `build/` für die Anzeige; andere Dateien werden nicht aufgeführt. Neben Programmen und Abbildern die Textdateien,
/// die der Build zum Nachlesen schreibt (dev#109): `listing`, `symbols`, `labels`, `vars`, `map`, `source` (Quelltext nach Includes, BASIC mit Zeilennummern)
fn ausgabeart(name: &str) -> Option<&'static str> {
    let l = name.to_lowercase();
    for (ende, art) in [(".sym.txt", "symbols"), (".labels.txt", "labels"), (".vars.txt", "vars"), (".map.txt", "map"), (".classic.txt", "source"), (".expanded.asm", "source"), (".expanded.sbas", "source")] {
        if l.ends_with(ende) { return Some(art); }
    }
    Some(match l.rsplit('.').next()? { "prg" | "xex" | "bin" | "crt" | "nes" | "a26" | "rom" | "sid" | "bas" => "program", "lst" => "listing", "vcdbg" | "vs" => "symbols", "d64" | "d71" | "d81" | "atr" => "disk", _ => return None })
}
/// Reihenfolge der Arten in der Anzeige
const ARTEN: &[&str] = &["program", "listing", "symbols", "labels", "vars", "map", "source", "disk"];
/// Erzeugte Dateien direkt in `build/` mit Größe und Änderungszeit (Millisekunden); Programme zuerst, dann Listing, Symbole, Abbilder
/// Dazu kommen die Abbilder der Disketten, die ihre Ausgabedatei anderswo haben
fn ausgaben(root: &Path, pf: &ProjectFile) -> Vec<Value> {
    let zeit = |m: &std::fs::Metadata| m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_millis() as u64);
    let mut v: Vec<(u8, String, &'static str, u64, u64)> = std::fs::read_dir(root.join("build")).into_iter().flat_map(|rd| rd.flatten()).filter_map(|e| {
        let name = e.file_name().to_string_lossy().into_owned(); let art = ausgabeart(&name)?; let m = e.metadata().ok().filter(|m| m.is_file())?;
        Some((ARTEN.iter().position(|a| *a == art).unwrap_or(ARTEN.len()) as u8, format!("build/{name}"), art, m.len(), zeit(&m)))
    }).collect();
    for (i, d) in pf.all_disks().enumerate() {
        let f = projfile::disk_file_nr(root, d, i);
        if v.iter().any(|x| x.1 == f) { continue; }
        let Ok(p) = vc_ide::safepath::resolve(root, &f) else { continue };
        if let Ok(m) = std::fs::metadata(p) { if m.is_file() { v.push((ARTEN.len() as u8 - 1, f, "disk", m.len(), zeit(&m))); } }
    }
    v.sort();
    v.into_iter().map(|(_, file, art, size, time)| json!({ "file": file, "kind": art, "size": size, "time": time })).collect()
}

/// Diskettenliste für die Anzeige: die gespeicherte, sonst die aus `files` bzw. allen Programmen abgeleitete (die Datei bleibt dabei unverändert)
fn diskliste(root: &Path, pf: &ProjectFile, d: &DiskSpec) -> Vec<Value> {
    let quellen = pf.source_files();
    let abgeleitet: Vec<DiskEntry> = if d.entries.is_empty() { quellen.iter().filter(|q| d.files.is_empty() || d.files.contains(&q.0)).map(|q| DiskEntry { source: q.0.clone(), ..Default::default() }).collect() } else { d.entries.clone() };
    abgeleitet.iter().map(|e| {
        let pfad = if e.source.is_empty() { &e.file } else { &e.source };
        let p = Path::new(pfad);
        let ext = if e.source.is_empty() { p.extension().unwrap_or_default().to_string_lossy().into_owned() } else if quellen.iter().any(|q| q.0 == e.source && q.1 == "basic") { "bas".into() } else { "xex".into() };
        let stem = p.file_stem().unwrap_or_default().to_string_lossy();
        let standard = if e.address.is_empty() { projfile::disk_default_name(&d.format, &stem, &ext) } else { projfile::disk_daten_name(&d.format, &stem, &e.part) };
        let editor = e.source.is_empty() && vc_media::diskdaten::ist_editordatei(&e.file);
        // GEOS-Datei (CVT): Name aus der Datei, Vorgabe „GEOS“ statt eines Dateityps
        let geos = projfile::disk_geos(root, &d.format, &DiskEntry { ftype: String::new(), ..e.clone() });
        let (standard, typ) = match &geos { Some((name, _)) => (name.clone(), "geos"), None => (standard, projfile::disk_default_type(e)) };
        json!({ "source": e.source, "file": e.file, "name": e.name, "type": e.ftype, "address": e.address, "part": e.part, "editor": editor, "defaultName": standard, "defaultType": typ, "geos": geos.is_some(), "missing": !root.join(pfad).is_file() })
    }).collect()
}
/// Neu gewählte Editor-Datei: je Teil ein Eintrag mit Vorgabeadresse
fn editoreintraege(root: &Path, data: &Path, e: &DiskEntry) -> Result<Vec<DiskEntry>, String> {
    vc_ide::safepath::resolve(root, &e.file)?;
    let d = vc_media::diskdaten::laden(root, data, &e.file)?;
    Ok(d.teile.iter().map(|(teil, _)| DiskEntry { file: e.file.clone(), part: teil.clone(), address: format!("${:04X}", d.standardadresse(teil)), ..Default::default() }).collect())
}
/// Programme, die aus den Quellen genommen werden, verschwinden auch von der Diskette
fn von_diskette(pf: &mut ProjectFile, weg: &[String]) {
    for d in pf.all_disks_mut() {
        d.files.retain(|f| !weg.contains(f));
        d.entries.retain(|e| !weg.contains(&e.source));
    }
}

/// Include-Struktur der Programme des Projekts (Ansicht „Projektstruktur“): Wurzeln sind die Programme der Projektdatei, dazu `main` (das Start-Programm)
pub fn struktur(root: &Path) -> Result<Value, String> {
    let (_, pf) = laden(root)?;
    let programme: Vec<String> = pf.source_files().iter().map(|q| q.0.clone()).collect();
    let mut v = crate::dateien::struktur(root, &programme);
    v["main"] = json!(pf.main_file());
    Ok(v)
}

/// Zustand des Projekts für die Seiten: Angaben, Ziele mit wählbaren Varianten, Quellen- und Diskettenstand, Probleme
pub fn info(root: &Path, data: &Path) -> Result<Value, String> {
    let (file, pf) = laden(root)?;
    let (fehler, warn) = pf.validate_getrennt(root);
    let quellen = pf.source_files();
    let fehlende: Vec<&String> = quellen.iter().map(|q| &q.0).filter(|f| !root.join(f).is_file()).collect();
    let main = pf.main_file();
    // Wählbare Emulatoren und Startziele kommen aus den globalen Einstellungen; „global…“ nennt, was ohne Angabe des Projekts gilt
    let einst = vc_ide::settings::effective();
    let installiert = vc_ide::targets::installed_systems(Some(data));
    let ziele: Vec<Value> = pf.targets.iter().map(|t| {
        let sys = system_von(t);
        let (speicher, stufen) = speicher(root, data, t);
        let name = installiert.iter().find(|i| i.id == sys).map(|i| i.name().to_string()).unwrap_or_else(|| sys.to_uppercase());
        let emus: Vec<Value> = einst.target(&sys).map(|c| c.emulators.iter().map(|e| json!({ "id": e.id, "name": e.display_name() })).collect()).unwrap_or_default();
        let global = { let k = einst.emulator_for(&sys).kind; if k.is_empty() { String::new() } else { vc_ide::targets::kind_label(&k).to_string() } };
        // ein in einen anderen Eintrag aufgegangenes Startziel zeigt die Seite als diesen Eintrag
        let start_on = einst.machine(&t.start_on).map(|m| m.id.clone()).unwrap_or_else(|| t.start_on.clone());
        let maschinen: Vec<Value> = einst.machines.iter().filter(|m| m.system() == sys || m.id == start_on).map(|m| json!({ "id": m.id, "name": m.display_name() })).collect();
        let global_start = einst.start_machine("", &sys).map(|m| m.display_name().to_string()).unwrap_or_default();
        json!({ "id": t.id, "system": sys, "name": name, "variant": t.variant, "variants": varianten(data, &sys), "emulator": t.emulator, "startOn": start_on, "illegals": t.illegals, "defaultEmulator": t.default_emulator,
            "emulators": emus, "globalEmulator": global, "machines": maschinen, "globalStart": global_start, "memory": speicher, "memories": stufen })
    }).collect();
    // `file`: eigene Angabe (leer = Vorgabe), `output`: die Datei, die beim Build entsteht
    let gebaut = projfile::gebaute_programme(root, &pf);
    let mut disks: Vec<Value> = pf.all_disks().enumerate().map(|(i, d)| {
        let st = projfile::disk_stand(root, data, &pf, i, &gebaut);
        let mut entries = diskliste(root, &pf, d);
        for e in &mut entries {
            let (source, file) = (e["source"].as_str().unwrap_or("").to_string(), e["file"].as_str().unwrap_or("").to_string());
            let pfad = if source.is_empty() { Some(file) } else { gebaut.iter().find(|g| g.0 == source).map(|g| g.1.clone()) };
            let eintrag = DiskEntry { file: e["file"].as_str().unwrap_or("").into(), address: e["address"].as_str().unwrap_or("").into(), part: e["part"].as_str().unwrap_or("").into(), ..Default::default() };
            e["blocks"] = json!(pfad.and_then(|p| projfile::disk_blocks_eintrag(root, data, &d.format, &eintrag, &p)));
        }
        json!({ "format": d.format, "name": d.name, "file": d.file, "output": projfile::disk_file_nr(root, d, i), "files": d.files, "entries": entries, "drive": if i == 0 { 0 } else { d.drive }, "total": st.total, "used": st.used, "problem": st.problem })
    }).collect();
    let disk = if disks.is_empty() { Value::Null } else { disks.remove(0) };
    Ok(json!({
        "file": file.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
        "name": pf.project.name, "description": pf.project.description, "main": pf.main, "mainEffective": main,
        "sources": quellen.iter().map(|q| json!({ "file": q.0, "kind": q.1 })).collect::<Vec<_>>(),
        "included": crate::dateien::eingebunden(root, &quellen.iter().map(|q| q.0.clone()).collect::<Vec<_>>()),
        "groups": pf.sources.len(), "sourceGroups": pf.sources.iter().map(|g| json!({ "kind": g.kind, "targets": g.targets, "dialect": g.dialect,
            "files": g.files.iter().map(|f| json!({ "file": f, "missing": !root.join(f).is_file() })).collect::<Vec<_>>() })).collect::<Vec<_>>(), "missing": fehlende, "targets": ziele, "disk": disk, "disks": disks, "turbo": pf.turbo.is_some(),
        "restoreTabs": pf.restore_tabs, "editorsOff": pf.editors_off, "dir": root.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(), "noPreview": pf.no_preview, "previewPossible": pf.targets.iter().any(|t| vc_ide::projbild::moeglich(if t.system.is_empty() { &t.id } else { &t.system })), "outputs": ausgaben(root, &pf), "errors": fehler, "warnings": warn,
    }))
}

/// Felder ändern: `name`, `description`, `main` (null/leer = erste Quelle), `restoreTabs`, `variant` (`{ id, variant }`). Gespeichert wird nur eine Datei ohne Fehler; sonst bleibt die Datei unverändert.
/// „Projekt für anderes System kopieren“ (Entwurf): macht `system` zum Normalziel (erster Eintrag) der Projektdatei im Ordner `root`.
/// Ist es schon ein Ziel, rückt es nur nach vorn; sonst wird es vorn eingefügt, die übrigen Ziele bleiben. Quellen werden nicht umgesetzt.
pub fn normalziel_setzen(root: &Path, data: &Path, system: &str) -> Result<(), String> {
    if !vc_ide::targets::installed_systems(Some(data)).iter().any(|i| i.id == system) { return Err(vc_i18n::t!("projekt-ziel-unbekannt", id = system).to_string()) }
    let (file, mut pf) = laden(root)?;
    match pf.targets.iter().position(|t| t.id == system || system_von(t) == system) {
        Some(i) => { let t = pf.targets.remove(i); pf.targets.insert(0, t); }
        None => pf.targets.insert(0, vc_ide::projfile::TargetDef { id: system.into(), system: system.into(), ..Default::default() }),
    }
    pf.save(&file)
}

/// „Programm hinzufügen“ (Karte „Weitere Programme“): Art nach Endung; die Datei kommt in die letzte passende Gruppe für alle Ziele, sonst in eine neue
fn programm_hinzu(root: &Path, pf: &mut ProjectFile, name: &str) -> Result<(), String> {
    let rel = vc_ide_model::fileops::safe_rel(name.trim()).map_err(|e| e.to_string())?.replace('\\', "/");
    let art = match rel.rsplit('.').next().unwrap_or("").to_lowercase().as_str() { "asm" | "s" => "asm", "bas" | "tur" | "sbas" | "lst" => "basic", _ => return Err(vc_i18n::t!("projekt-kein-programmtyp", f = &rel).to_string()) };
    if !root.join(&rel).is_file() { return Err(vc_i18n::t!("projfile-f-datei-fehlt", f = &rel).to_string()) }
    if pf.source_files().iter().any(|q| q.0 == rel) { return Err(vc_i18n::t!("projekt-quelle-schon-da", f = &rel).to_string()) }
    match pf.sources.last_mut().filter(|g| g.kind == art && g.targets.is_empty() && g.convert.is_none() && g.dialect.is_empty()) {
        Some(g) => g.files.push(rel),
        None => pf.sources.push(vc_ide::projfile::Source { kind: art.into(), files: vec![rel], ..Default::default() }),
    }
    Ok(())
}
/// Zwei Programme in der Build-Reihenfolge tauschen. In einer Gruppe nur die Plätze; über Gruppen hinweg behält jede Datei Art, Dialekt und Ziele ihrer Gruppe,
/// die Gruppen werden dann neu gebildet (benachbarte mit gleichen Angaben zusammen).
fn programme_tauschen(pf: &mut ProjectFile, a: &str, b: &str) -> Result<(), String> {
    let ort = |f: &str| pf.sources.iter().enumerate().find_map(|(g, s)| s.files.iter().position(|x| x == f).map(|i| (g, i))).ok_or_else(|| vc_i18n::t!("projekt-quelle-unbekannt", f = f).to_string());
    let (pa, pb) = (ort(a)?, ort(b)?);
    // die Startvorgabe (erstes Programm) darf sich durch das Verschieben nicht ändern
    let vorher = pf.main_file();
    if pa.0 == pb.0 { pf.sources[pa.0].files.swap(pa.1, pb.1); }
    else {
        let mut flach: Vec<(String, vc_ide::projfile::Source)> = pf.sources.iter().flat_map(|g| { let mut k = g.clone(); k.files.clear(); g.files.iter().map(move |f| (f.clone(), k.clone())) }).collect();
        let (i, j) = (flach.iter().position(|x| x.0 == a).unwrap_or(0), flach.iter().position(|x| x.0 == b).unwrap_or(0));
        flach.swap(i, j);
        let leere: Vec<vc_ide::projfile::Source> = pf.sources.iter().filter(|g| g.files.is_empty()).cloned().collect();
        let mut neu: Vec<vc_ide::projfile::Source> = Vec::new();
        for (f, k) in flach {
            match neu.last_mut().filter(|g| g.kind == k.kind && g.targets == k.targets && g.dialect == k.dialect && g.convert == k.convert) {
                Some(g) => g.files.push(f),
                None => { let mut g = k; g.files.push(f); neu.push(g); }
            }
        }
        neu.extend(leere); pf.sources = neu;
    }
    if pf.main.is_none() && pf.main_file() != vorher { pf.main = vorher; }
    Ok(())
}

/// Eingegebene Ausgabedatei einer Diskette prüfen und vereinheitlichen; leer = Vorgabe. Die Endung muss zum Format passen (fehlt sie,
/// wird sie ergänzt), und außerhalb von `build/` wird keine vorhandene Datei zum Ziel
fn abbilddatei(root: &Path, spec: &DiskSpec, nr: usize, eingabe: &str) -> Result<String, String> {
    let mut f = eingabe.trim().replace('\\', "/");
    while let Some(r) = f.strip_prefix("./") { f = r.to_string(); }
    if f.is_empty() { return Ok(f) }
    match Path::new(&f).extension() {
        None => f = format!("{f}.{}", spec.format),
        Some(e) if e.eq_ignore_ascii_case(&spec.format) => {}
        Some(_) => return Err(vc_i18n::t!("projekt-diskdatei-endung", e = &spec.format).to_string()),
    }
    let ziel = vc_ide::safepath::resolve(root, &f)?;
    if f != spec.file && !f.starts_with("build/") && ziel.exists() { return Err(vc_i18n::t!("projekt-diskdatei-vorhanden", f = &f).to_string()) }
    let vorgabe = projfile::disk_file_nr(root, &DiskSpec { file: String::new(), ..spec.clone() }, nr);
    Ok(if f == vorgabe { String::new() } else { f })
}

pub fn setzen(root: &Path, data: &Path, a: &Value) -> Result<Value, String> {
    let (file, mut pf) = laden(root)?;
    pf.disks_nachruecken();
    if let Some(n) = a["name"].as_str() { pf.project.name = n.trim().to_string(); }
    if let Some(d) = a["description"].as_str() { pf.project.description = d.trim().to_string(); }
    if a.get("main").is_some() { pf.main = a["main"].as_str().map(str::trim).filter(|m| !m.is_empty()).map(String::from); }
    if let Some(b) = a["restoreTabs"].as_bool() { pf.restore_tabs = b; }
    if let Some(b) = a["noPreview"].as_bool() { pf.no_preview = b; }
    if let Some(l) = a.get("editorsOff").and_then(Value::as_array) { pf.set_editors_off(&l.iter().filter_map(|x| x.as_str().map(String::from)).collect::<Vec<_>>())?; }
    if let Some(f) = a["programAdd"].as_str() { programm_hinzu(root, &mut pf, f)?; }
    if let Some(s) = a.get("programSwap").and_then(Value::as_object) {
        let hole = |k: &str| s.get(k).and_then(Value::as_str).unwrap_or("").to_string();
        programme_tauschen(&mut pf, &hole("a"), &hole("b"))?;
    }
    if let Some(v) = a.get("variant").filter(|v| v.is_object()) {
        let id = v["id"].as_str().unwrap_or(""); let var = v["variant"].as_str().unwrap_or("");
        let t = pf.targets.iter_mut().find(|t| t.id == id).ok_or_else(|| vc_i18n::t!("projekt-ziel-unbekannt", id = id))?;
        let sys = system_von(t);
        let ok = varianten(data, &sys); if !var.is_empty() && !ok.iter().any(|x| x == var) { return Err(vc_i18n::t!("projekt-variante-unbekannt", v = var)) }
        t.variant = var.to_string();
    }
    if let Some(m) = a.get("memory").filter(|m| m.is_object()) {
        speicher_setzen(root, data, &mut pf, m["id"].as_str().unwrap_or(""), m["memory"].as_str().unwrap_or(""))?;
    }
    if let Some(sys) = a["addTarget"].as_str().map(str::trim).filter(|x| !x.is_empty()) {
        if !vc_ide::targets::installed_systems(Some(data)).iter().any(|i| i.id == sys) { return Err(vc_i18n::t!("projekt-ziel-unbekannt", id = sys).to_string()) }
        if pf.targets.iter().any(|t| t.id == sys || system_von(t) == sys) { return Err(vc_i18n::t!("projekt-ziel-schon-da", id = sys).to_string()) }
        pf.targets.push(vc_ide::projfile::TargetDef { id: sys.into(), system: sys.into(), ..Default::default() });
    }
    if let Some(id) = a["removeTarget"].as_str() {
        if pf.targets.len() <= 1 { return Err(vc_i18n::t!("projekt-letztes-ziel").to_string()) }
        if !pf.targets.iter().any(|t| t.id == id) { return Err(vc_i18n::t!("projekt-ziel-unbekannt", id = id).to_string()) }
        pf.targets.retain(|t| t.id != id); for g in &mut pf.sources { g.targets.retain(|x| x != id); }
    }
    if let Some(g) = a.get("groupSet").and_then(|g| g.as_object()) {
        let i = g.get("i").and_then(|x| x.as_u64()).unwrap_or(u64::MAX) as usize; let src = pf.sources.get_mut(i).ok_or_else(|| vc_i18n::t!("projekt-gruppe-unbekannt").to_string())?;
        if let Some(d) = g.get("dialect").and_then(|x| x.as_str()) { src.dialect = d.trim().to_string(); }
    }
    if let Some(f) = a["fileRemove"].as_str() {
        for g in &mut pf.sources { g.files.retain(|x| x != f); } von_diskette(&mut pf, &[f.to_string()]); if pf.main.as_deref() == Some(f) { pf.main = None; }
    }
    if let Some(t) = a.get("targetSet").and_then(|t| t.as_object()) {
        let id = t.get("id").and_then(|x| x.as_str()).unwrap_or(""); let td = pf.targets.iter_mut().find(|x| x.id == id).ok_or_else(|| vc_i18n::t!("projekt-ziel-unbekannt", id = id).to_string())?;
        if let Some(v) = t.get("illegals").and_then(|x| x.as_str()) { td.illegals = v.trim().to_string(); }
        if let Some(v) = t.get("startOn").and_then(|x| x.as_str()) { td.start_on = v.trim().to_string(); }
        if let Some(v) = t.get("defaultEmulator").and_then(|x| x.as_str()) { td.default_emulator = v.trim().to_string(); }
    }
    if let Some(n) = a["diskStart"].as_u64() {
        if !pf.disk_start(root, n as usize) { return Err(vc_i18n::t!("projekt-diskette-unbekannt").to_string()) }
    }
    if let Some(d) = a.get("disk") {
        // `diskNr` wählt die Diskette (ab 0); die Nummer hinter der letzten legt eine weitere an
        let nr = a["diskNr"].as_u64().unwrap_or(0) as usize;
        let anzahl = pf.all_disks().count();
        let unbekannt = || vc_i18n::t!("projekt-diskette-unbekannt").to_string();
        if d.is_null() { if !pf.disk_remove(root, nr) && nr > 0 { return Err(unbekannt()) } }
        else if let Some(o) = d.as_object() {
            if nr > anzahl { return Err(unbekannt()) }
            let vorlage = pf.disk.as_ref().map_or_else(|| "d64".to_string(), |d| d.format.clone());
            let mut cur = pf.all_disks().nth(nr).cloned().unwrap_or(DiskSpec { format: vorlage, ..Default::default() });
            let alt = cur.clone();
            if let Some(f) = o.get("format").and_then(|x| x.as_str()) { cur.format = f.to_string(); }
            if !matches!(cur.format.as_str(), "d64" | "d71" | "d81" | "atr") { return Err(vc_i18n::t!("projekt-diskformat-unbekannt", f = &cur.format).to_string()) }
            if let Some(n) = o.get("name").and_then(|x| x.as_str()) { cur.name = n.trim().to_string(); }
            // ein Abbild mit eigenem Namen behält ihn, nur die Endung folgt dem Format
            if !cur.file.is_empty() && o.contains_key("format") { cur.file = Path::new(&cur.file).with_extension(&cur.format).to_string_lossy().replace('\\', "/"); }
            if let Some(f) = o.get("file").and_then(|x| x.as_str()) { cur.file = abbilddatei(root, &cur, nr, f)?; }
            if let Some(n) = o.get("drive").and_then(|x| x.as_u64()) { cur.drive = if nr == 0 { 0 } else { u8::try_from(n).unwrap_or(u8::MAX) }; }
            if let Some(v) = o.get("files").and_then(|x| x.as_array()) { cur.files = v.iter().filter_map(|x| x.as_str().map(String::from)).collect(); }
            if let Some(v) = o.get("entries").and_then(|x| x.as_array()) {
                // eine leere Liste hieße wieder „alle Programme“: dafür gibt es „Abbild entfernen“
                if v.is_empty() { return Err(vc_i18n::t!("projekt-diskliste-leer").to_string()) }
                let mut neu: Vec<DiskEntry> = vec![];
                for x in v {
                    let e: DiskEntry = serde_json::from_value(x.clone()).map_err(|e| e.to_string())?;
                    if e.address == "auto" { neu.extend(editoreintraege(root, data, &e)?); } else { neu.push(e); }
                }
                for e in &neu { if !e.file.is_empty() && !alt.entries.iter().any(|x| x.file == e.file) && !root.join(&e.file).is_file() { return Err(vc_i18n::t!("projfile-f-datei-fehlt", f = &e.file).to_string()) } }
                cur.entries = neu; cur.spiegeln();
            }
            if nr == anzahl { pf.disk_add(root, cur); } else if let Some(d) = pf.all_disks_mut().nth(nr) { *d = cur; }
        }
    }
    let (fehler, _) = pf.validate_getrennt(root);
    if let Some(e) = fehler.first() { return Err(vc_i18n::t!("projekt-nicht-gespeichert", grund = e)) }
    pf.save(&file)?;
    info(root, data)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn kopie(name: &str) -> std::path::PathBuf {
        let w = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let d = std::env::temp_dir().join(format!("vc_projekt_{name}_{}", std::process::id())); let _ = std::fs::remove_dir_all(&d);
        fn kopieren(a: &Path, b: &Path) { std::fs::create_dir_all(b).unwrap(); for e in std::fs::read_dir(a).unwrap().flatten() { let (p, q) = (e.path(), b.join(e.file_name())); if p.is_dir() { kopieren(&p, &q) } else { std::fs::copy(&p, &q).unwrap(); } } }
        kopieren(&w.join("examples/c64/jumprun"), &d); d
    }
    #[test] fn normalziel_wird_erstes_ziel() {
        let (d, data) = (kopie("nz"), std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data"));
        normalziel_setzen(&d, &data, "atari8").unwrap();
        let v = info(&d, &data).unwrap(); assert_eq!(v["targets"][0]["id"], "atari8"); assert_eq!(v["targets"].as_array().unwrap().len(), 2);
        normalziel_setzen(&d, &data, "c64").unwrap(); assert_eq!(info(&d, &data).unwrap()["targets"][0]["id"], "c64");
        assert!(normalziel_setzen(&d, &data, "gibtsnicht").is_err()); std::fs::remove_dir_all(d).ok();
    }
    #[test] fn ziele_hinzufuegen_und_entfernen() {
        let (d, data) = (kopie("ziele"), std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data"));
        let v = setzen(&d, &data, &json!({ "addTarget": "atari8" })).unwrap(); assert_eq!(v["targets"].as_array().unwrap().len(), 2);
        assert!(setzen(&d, &data, &json!({ "addTarget": "atari8" })).is_err(), "doppelt");
        assert!(setzen(&d, &data, &json!({ "addTarget": "gibtsnicht" })).is_err());
        let v = setzen(&d, &data, &json!({ "removeTarget": "atari8" })).unwrap(); assert_eq!(v["targets"].as_array().unwrap().len(), 1);
        assert!(setzen(&d, &data, &json!({ "removeTarget": "c64" })).is_err(), "das letzte Ziel bleibt"); std::fs::remove_dir_all(d).ok();
    }
    #[test] fn dialekt_ziele_und_diskette_aendern() {
        let (d, data) = (kopie("qg"), std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data"));
        let v = setzen(&d, &data, &json!({ "groupSet": { "i": 0, "dialect": "turbo_basic_xl" } })).unwrap(); assert_eq!(v["sourceGroups"][0]["dialect"], "turbo_basic_xl");
        assert!(setzen(&d, &data, &json!({ "groupSet": { "i": 99, "dialect": "" } })).is_err(), "Gruppe unbekannt");
        let v = setzen(&d, &data, &json!({ "targetSet": { "id": "c64", "illegals": "warn" } })).unwrap(); assert!(v["targets"][0].is_object());
        assert!(setzen(&d, &data, &json!({ "disk": { "format": "xx" } })).is_err());
        let v = setzen(&d, &data, &json!({ "disk": { "format": "d81", "name": "TEST" } })).unwrap(); assert_eq!(v["disk"]["format"], "d81");
        let v = setzen(&d, &data, &json!({ "disk": null })).unwrap(); assert!(v["disk"].is_null()); std::fs::remove_dir_all(d).ok();
    }
    #[test] fn speicherstufe_und_altes_c16_ziel() {
        let data = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let d = std::env::temp_dir().join(format!("vc_projekt_c16_{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("a.asm"), " .target c16\n .org $2000\n rts\n").unwrap();
        let alt = r#"{"format":1,"project":{"name":"a"},"targets":[{"id":"c16","system":"c16","variant":"pal"}],"sources":[{"targets":["c16"],"kind":"asm","files":["a.asm"]}]}"#;
        std::fs::write(d.join("a.vcprj"), alt).unwrap();
        let v = info(&d, &data).unwrap(); let z = &v["targets"][0];
        assert_eq!((z["system"].as_str(), z["memory"].as_str(), z["memories"].as_array().unwrap().len()), (Some("plus4"), Some("16k"), 3));
        assert_eq!(vc_ide::launch::project_args(&data, &d, "c16"), ["-model", "c16", "-ramsize", "16"]);
        // dieselbe Stufe: die Datei bleibt `c16`
        setzen(&d, &data, &json!({ "memory": { "id": "c16", "memory": "16k" } })).unwrap();
        assert_eq!(ProjectFile::load(&d.join("a.vcprj")).unwrap().targets[0].system, "c16");
        assert!(setzen(&d, &data, &json!({ "memory": { "id": "c16", "memory": "8k" } })).is_err());
        let v = setzen(&d, &data, &json!({ "memory": { "id": "c16", "memory": "32k" } })).unwrap();
        assert_eq!((v["targets"][0]["id"].as_str(), v["targets"][0]["memory"].as_str()), (Some("plus4"), Some("32k")));
        assert_eq!(v["sourceGroups"][0]["targets"][0], "plus4");
        assert_eq!(vc_ide::launch::project_args(&data, &d, "plus4"), ["-model", "c16", "-ramsize", "32"]);
        assert_eq!(vc_ide::launch::project_args(&data, &d, "c16"), ["-model", "c16", "-ramsize", "32"], "`.target c16`: das Projekt gilt");
        setzen(&d, &data, &json!({ "variant": { "id": "plus4", "variant": "ntsc" } })).unwrap();
        setzen(&d, &data, &json!({ "memory": { "id": "plus4", "memory": "64k" } })).unwrap();
        assert_eq!(vc_ide::launch::project_args(&data, &d, "plus4"), ["-model", "plus4ntsc", "-ramsize", "64"]);
        std::fs::remove_dir_all(d).ok();
    }
    #[test] fn programme_hinzufuegen_und_tauschen() {
        let (d, data) = (kopie("prog"), std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data"));
        let start = info(&d, &data).unwrap()["mainEffective"].as_str().unwrap().to_string();
        std::fs::write(d.join("a2.asm"), "rts\n").unwrap(); std::fs::write(d.join("b2.bas"), "10 end\n").unwrap(); std::fs::write(d.join("t.txt"), "x").unwrap();
        assert!(setzen(&d, &data, &json!({ "programAdd": "t.txt" })).is_err(), "kein Programm");
        assert!(setzen(&d, &data, &json!({ "programAdd": "../a2.asm" })).is_err(), "außerhalb");
        setzen(&d, &data, &json!({ "programAdd": "a2.asm" })).unwrap();
        let v = setzen(&d, &data, &json!({ "programAdd": "b2.bas" })).unwrap();
        assert!(setzen(&d, &data, &json!({ "programAdd": "b2.bas" })).is_err(), "doppelt");
        assert_eq!(v["sources"].as_array().unwrap().last().unwrap(), &json!({ "file": "b2.bas", "kind": "basic" }));
        let v = setzen(&d, &data, &json!({ "programSwap": { "a": "a2.asm", "b": "b2.bas" } })).unwrap();
        let l: Vec<&str> = v["sources"].as_array().unwrap().iter().map(|q| q["file"].as_str().unwrap()).collect();
        assert_eq!(&l[l.len() - 2..], &["b2.bas", "a2.asm"]); assert_eq!(v["sources"].as_array().unwrap().iter().find(|q| q["file"] == "a2.asm").unwrap()["kind"], "asm", "die Art wandert mit");
        assert_eq!(v["mainEffective"], json!(start), "das Start-Programm bleibt");
        assert!(setzen(&d, &data, &json!({ "programSwap": { "a": "a2.asm", "b": "fehlt.asm" } })).is_err());
        std::fs::remove_dir_all(d).ok();
    }
    #[test] fn ausgaben_und_projektbild() {
        let (d, data) = (kopie("aus"), std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data"));
        let _ = std::fs::remove_dir_all(d.join("build")); std::fs::create_dir_all(d.join("build")).unwrap();
        for f in ["x.vcdbg", "x.prg", "x.lst", "x.sym.txt", "x.d64", "x.vs", "x.labels.txt", "x.vars.txt", "x.map.txt", "x.classic.txt", "x.expanded.asm", "x.bmap.json", "notiz.txt"] { std::fs::write(d.join("build").join(f), "abc").unwrap(); }
        let v = info(&d, &data).unwrap();
        let l: Vec<(&str, &str)> = v["outputs"].as_array().unwrap().iter().map(|o| (o["kind"].as_str().unwrap(), o["file"].as_str().unwrap())).collect();
        assert_eq!(l, [("program", "build/x.prg"), ("listing", "build/x.lst"), ("symbols", "build/x.sym.txt"), ("symbols", "build/x.vcdbg"), ("symbols", "build/x.vs"), ("labels", "build/x.labels.txt"),
                       ("vars", "build/x.vars.txt"), ("map", "build/x.map.txt"), ("source", "build/x.classic.txt"), ("source", "build/x.expanded.asm"), ("disk", "build/x.d64")]);
        assert_eq!(v["outputs"][0]["size"], 3);
        assert_eq!(setzen(&d, &data, &json!({ "noPreview": true })).unwrap()["noPreview"], true);
        assert_eq!(setzen(&d, &data, &json!({ "noPreview": false })).unwrap()["noPreview"], false);
        std::fs::remove_dir_all(d).ok();
    }
    #[test] fn diskettenliste_bleibt_abwaertskompatibel() {
        let (d, data) = (kopie("dl"), std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data"));
        let v = setzen(&d, &data, &json!({ "disk": { "format": "d64" } })).unwrap();
        let start = v["mainEffective"].as_str().unwrap().to_string();
        assert_eq!(v["disk"]["entries"][0]["source"], json!(start), "ohne Liste: die Programme");
        std::fs::write(d.join("level1.bin"), "daten").unwrap();
        assert!(setzen(&d, &data, &json!({ "disk": { "entries": [] } })).is_err());
        assert!(setzen(&d, &data, &json!({ "disk": { "entries": [{ "file": "fehlt.bin" }] } })).is_err());
        assert!(setzen(&d, &data, &json!({ "disk": { "entries": [{ "file": "../x" }] } })).is_err(), "außerhalb");
        assert!(setzen(&d, &data, &json!({ "disk": { "entries": [{ "file": "level1.bin", "name": "A*B" }] } })).is_err());
        let v = setzen(&d, &data, &json!({ "disk": { "entries": [{ "source": start, "name": "SPIEL" }, { "file": "level1.bin", "type": "usr" }] } })).unwrap();
        assert_eq!(v["disk"]["files"], json!([start]), "`files` nennt weiter die Programme"); assert_eq!(v["disk"]["entries"][1]["defaultName"], "LEVEL1"); assert_eq!(v["disk"]["entries"][1]["defaultType"], "seq");
        // fehlt die Datei später, ist das ein Hinweis: speichern geht weiter
        std::fs::remove_file(d.join("level1.bin")).unwrap();
        let v = setzen(&d, &data, &json!({ "description": "x" })).unwrap(); assert_eq!(v["disk"]["entries"][1]["missing"], true); assert!(!v["warnings"].as_array().unwrap().is_empty());
        // Programm aus den Quellen: auch von der Diskette
        std::fs::write(d.join("zwei.asm"), "rts\n").unwrap();
        setzen(&d, &data, &json!({ "programAdd": "zwei.asm" })).unwrap();
        setzen(&d, &data, &json!({ "disk": { "entries": [{ "source": start }, { "source": "zwei.asm" }] } })).unwrap();
        let v = setzen(&d, &data, &json!({ "fileRemove": "zwei.asm" })).unwrap(); assert_eq!(v["disk"]["entries"].as_array().unwrap().len(), 1); assert_eq!(v["disk"]["files"], json!([start]));
        std::fs::remove_dir_all(d).ok();
    }
    #[test] fn mehrere_disketten_anlegen_aendern_entfernen() {
        let (d, data) = (kopie("md"), std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data"));
        let dir = d.file_name().unwrap().to_string_lossy().into_owned();
        setzen(&d, &data, &json!({ "disk": null })).unwrap();
        setzen(&d, &data, &json!({ "disk": { "format": "d81" } })).unwrap();
        let v = setzen(&d, &data, &json!({ "diskNr": 1, "disk": {} })).unwrap();
        assert_eq!(v["disks"][0]["format"], "d81", "Format der ersten"); assert_eq!(v["disks"][0]["output"], format!("build/{dir}-2.d81"));
        assert!(setzen(&d, &data, &json!({ "diskNr": 5, "disk": {} })).is_err());
        assert!(setzen(&d, &data, &json!({ "diskNr": 5, "disk": null })).is_err());
        assert!(setzen(&d, &data, &json!({ "diskNr": 1, "disk": { "file": format!("build/{}.D81", dir.to_uppercase()) } })).is_err(), "gleiche Datei wie die erste");
        assert!(setzen(&d, &data, &json!({ "diskNr": 1, "disk": { "file": "build/x.d64" } })).is_err(), "Endung passt nicht");
        assert!(setzen(&d, &data, &json!({ "diskNr": 1, "disk": { "file": "../x.d81" } })).is_err(), "außerhalb");
        std::fs::write(d.join("meins.d81"), "x").unwrap();
        assert!(setzen(&d, &data, &json!({ "diskNr": 1, "disk": { "file": "meins.d81" } })).is_err(), "vorhandene Datei außerhalb von build/");
        let v = setzen(&d, &data, &json!({ "diskNr": 1, "disk": { "file": "abbild/daten", "name": "DATEN" } })).unwrap();
        assert_eq!(v["disks"][0]["file"], "abbild/daten.d81"); assert_eq!(v["disk"]["name"], "", "die erste bleibt");
        std::fs::create_dir_all(d.join("abbild")).unwrap(); std::fs::write(d.join("abbild/daten.d81"), "x").unwrap();
        let v = info(&d, &data).unwrap(); assert!(v["outputs"].as_array().unwrap().iter().any(|o| o["file"] == "abbild/daten.d81" && o["kind"] == "disk"));
        let v = setzen(&d, &data, &json!({ "disk": null })).unwrap();
        assert_eq!(v["disk"]["name"], "DATEN"); assert_eq!(v["disks"], json!([]));
        std::fs::remove_dir_all(d).ok();
    }
    #[test] fn startdiskette_tauschen_belegung_und_hinweise() {
        let (d, data) = (kopie("start"), std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data"));
        let _ = std::fs::remove_dir_all(d.join("build"));
        let dir = d.file_name().unwrap().to_string_lossy().into_owned();
        setzen(&d, &data, &json!({ "disk": null })).unwrap();
        setzen(&d, &data, &json!({ "disk": { "format": "d64", "name": "EINS" } })).unwrap();
        std::fs::write(d.join("klein.bin"), vec![1u8; 600]).unwrap(); std::fs::write(d.join("gross.bin"), vec![1u8; 700 * 254]).unwrap();
        setzen(&d, &data, &json!({ "diskNr": 1, "disk": { "name": "ZWEI" } })).unwrap();
        let v = setzen(&d, &data, &json!({ "diskNr": 1, "disk": { "entries": [{ "file": "klein.bin" }] } })).unwrap();
        assert_eq!(v["disk"]["problem"], Value::Null, "vor dem ersten Bau fehlen nur die Programme");
        assert_eq!((v["disks"][0]["total"].as_u64(), v["disks"][0]["entries"][0]["blocks"].as_u64()), (Some(664), Some(3)));
        assert_eq!(v["disks"][0]["used"], Value::Null, "noch kein Abbild");
        let (_, pf) = laden(&d).unwrap();
        projfile::make_disk(&d, &data, &pf, &pf.disks[0], &[]).unwrap();   // schreibt unter dem Namen der ersten
        std::fs::rename(d.join(format!("build/{dir}.d64")), d.join(format!("build/{dir}-2.d64"))).unwrap();
        assert_eq!(info(&d, &data).unwrap()["disks"][0]["used"], 3);
        let v = setzen(&d, &data, &json!({ "diskStart": 1 })).unwrap();
        assert_eq!((v["disk"]["name"].as_str(), v["disk"]["output"].as_str()), (Some("ZWEI"), Some(format!("build/{dir}-2.d64").as_str())), "die Datei bleibt bei der Diskette");
        assert_eq!(v["disks"][0]["output"], format!("build/{dir}.d64"));
        let v = setzen(&d, &data, &json!({ "diskStart": 1 })).unwrap();
        assert_eq!((v["disk"]["name"].as_str(), v["disk"]["file"].as_str(), v["disks"][0]["file"].as_str()), (Some("EINS"), Some(""), Some("")), "zurückgetauscht: wieder die Vorgaben");
        assert!(setzen(&d, &data, &json!({ "diskStart": 7 })).is_err());
        let v = setzen(&d, &data, &json!({ "diskNr": 1, "disk": { "entries": [{ "file": "gross.bin" }] } })).unwrap();
        assert!(v["disks"][0]["problem"].as_str().unwrap().contains("700"), "{}", v["disks"][0]["problem"]);
        std::fs::remove_file(d.join("gross.bin")).unwrap();
        assert!(info(&d, &data).unwrap()["disks"][0]["problem"].as_str().unwrap().contains("gross.bin"));
        std::fs::remove_dir_all(d).ok();
    }
    #[test] fn laufwerke_weiterer_disketten() {
        let (d, data) = (kopie("lw"), std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data"));
        setzen(&d, &data, &json!({ "disk": null })).unwrap();
        setzen(&d, &data, &json!({ "disk": { "format": "d64" } })).unwrap();
        setzen(&d, &data, &json!({ "diskNr": 1, "disk": {} })).unwrap();
        let v = setzen(&d, &data, &json!({ "diskNr": 2, "disk": {} })).unwrap(); assert_eq!(v["disks"][0]["drive"], 0, "Vorgabe: nicht einlegen");
        assert!(!std::fs::read_to_string(find(&d).unwrap()).unwrap().contains("\"drive\""), "0 wird nicht geschrieben");
        let v = setzen(&d, &data, &json!({ "diskNr": 1, "disk": { "drive": 9 } })).unwrap(); assert_eq!(v["disks"][0]["drive"], 9);
        let e = setzen(&d, &data, &json!({ "diskNr": 2, "disk": { "drive": 9 } })).unwrap_err(); assert!(e.contains("9") && e.contains("D2:"), "{e}");
        assert!(setzen(&d, &data, &json!({ "diskNr": 2, "disk": { "drive": 12 } })).is_err());
        setzen(&d, &data, &json!({ "diskNr": 2, "disk": { "drive": 10, "name": "C" } })).unwrap();
        let v = setzen(&d, &data, &json!({ "diskStart": 2 })).unwrap();
        assert_eq!((v["disk"]["name"].as_str(), v["disk"]["drive"].as_u64(), v["disks"][1]["drive"].as_u64()), (Some("C"), Some(0), Some(10)), "die bisherige Startdiskette übernimmt das Laufwerk");
        let v = setzen(&d, &data, &json!({ "disk": null })).unwrap();
        assert_eq!(v["disk"]["drive"], 0, "nachgerückt: Startlaufwerk"); assert!(!std::fs::read_to_string(find(&d).unwrap()).unwrap().contains("\"drive\": 9"));
        std::fs::remove_dir_all(d).ok();
    }
    #[test] fn info_nennt_name_ziele_varianten_und_quellen() {
        let (d, data) = (kopie("info"), std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data"));
        let v = info(&d, &data).unwrap();
        assert!(!v["name"].as_str().unwrap().is_empty()); assert_eq!(v["targets"][0]["system"], "c64"); let vs = v["targets"][0]["variants"].as_array().unwrap(); assert!(vs.contains(&json!("pal")) && vs.contains(&json!("ntsc")));
        assert!(!v["sources"].as_array().unwrap().is_empty()); assert_eq!(v["errors"], json!([])); std::fs::remove_dir_all(d).ok();
    }
    #[test] fn aenderungen_werden_gespeichert_und_ungueltige_abgelehnt() {
        let (d, data) = (kopie("setzen"), std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data"));
        let v = setzen(&d, &data, &json!({ "name": "  Neuer Name ", "description": "Text" })).unwrap(); assert_eq!(v["name"], "Neuer Name"); assert_eq!(v["description"], "Text");
        assert_eq!(info(&d, &data).unwrap()["name"], "Neuer Name", "steht in der Datei");
        let e = setzen(&d, &data, &json!({ "name": "  " })).unwrap_err(); assert!(e.contains(""), "{e}");
        assert_eq!(info(&d, &data).unwrap()["name"], "Neuer Name", "ungültig: Datei unverändert");
        assert!(setzen(&d, &data, &json!({ "main": "gibts-nicht.asm" })).is_err());
        let v = setzen(&d, &data, &json!({ "variant": { "id": v_id(&info(&d, &data).unwrap()), "variant": "ntsc" } })).unwrap(); assert_eq!(v["targets"][0]["variant"], "ntsc");
        assert!(setzen(&d, &data, &json!({ "variant": { "id": v_id(&v), "variant": "secam" } })).is_err());
        std::fs::remove_dir_all(d).ok();
    }
    fn v_id(v: &Value) -> String { v["targets"][0]["id"].as_str().unwrap().to_string() }
}
