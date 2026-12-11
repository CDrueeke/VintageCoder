// SPDX-License-Identifier: GPL-3.0-or-later
//! Startet ein gebautes Programm im passenden externen Emulator (VICE, atari800, Xemu).
use std::path::Path;
use std::process::Child;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::Mutex;

/// Es läuft höchstens ein per F5 gestarteter Emulator; ein neuer Start beendet den alten.
static RUNNING: Mutex<Option<Run>> = Mutex::new(None);
static GENERATION: AtomicU64 = AtomicU64::new(0);
/// Anzahl der Starts, die im Hintergrund noch anlaufen (Xemu meldet sich erst nach dem Hochfahren an)
static STARTET: AtomicUsize = AtomicUsize::new(0);
/// Der Emulator wurde noch während des Anlaufs ordentlich geschlossen; [`poll_exit`] meldet das einmal
static IM_ANLAUF_BEENDET: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Läuft ein Emulatorstart noch an?
pub fn startet() -> bool { STARTET.load(Ordering::SeqCst) > 0 }

/// Ergebnis eines Xemu-Anlaufs verbuchen; `generation` ist die des Starts (inzwischen ersetzte oder beendete Starts bleiben still)
fn anlauf_ende(r: Result<Option<Child>, vc_emu::XemuStart>, generation: u64) {
    let aktuell = GENERATION.load(Ordering::SeqCst) == generation;
    match r {
        Ok(Some(c)) if !aktuell => kill(Run::new(c)),       // wurde inzwischen ersetzt oder beendet: dieser Xemu verfällt
        Ok(Some(c)) => register(c),
        Ok(None) => {}
        Err(vc_emu::XemuStart::Geschlossen(_)) => if aktuell { IM_ANLAUF_BEENDET.store(true, Ordering::SeqCst) },
        Err(vc_emu::XemuStart::Fehler(e)) => if aktuell { eprintln!("MEGA65-Start: {e}"); ASYNC_ERRORS.lock().unwrap_or_else(|x| x.into_inner()).push(vc_i18n::t!("launch-mega65-start-fehlgeschlagen-e", e = &e).to_string()); },
    }
}
/// Fehler aus Starts, die im Hintergrund laufen (MEGA65/Xemu: Programm wird erst nach dem Hochfahren geladen); die Oberfläche holt sie ab
static ASYNC_ERRORS: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// Fehlermeldungen aus Hintergrundstarts abholen (leer, wenn nichts schiefging)
pub fn take_errors() -> Vec<String> { std::mem::take(&mut *ASYNC_ERRORS.lock().unwrap_or_else(|e| e.into_inner())) }

/// Windows: Pfade mit dem Präfix `\\?\` (aus `canonicalize`) versteht kein Emulator (VICE: „Cannot open file“), deshalb ohne Präfix übergeben.
fn ohne_praefix(p: &Path) -> std::path::PathBuf { let t = p.to_string_lossy(); match t.strip_prefix(r"\\?\") { Some(r) if !r.starts_with("UNC\\") => std::path::PathBuf::from(r), _ => p.to_path_buf() } }

/// Ein gestarteter Emulator samt seiner Prozessgruppe. Unter macOS/Linux ist `x64sc` oft eine Kette von Shell-Wrappern (`x64sc` → `VICE.sh` → das eigentliche VICE);
/// beendet man nur den ersten Prozess, bleibt VICE offen. Darum gehört zum Emulator der ganze Nachkommenbaum.
struct Run { child: Child, /** Prozessgruppe, wenn der Emulator ihr Anführer ist (siehe [`isolate`]) */ grp: Option<i32>, done: Option<std::process::ExitStatus>, /** ASCII-Pfade für VICE unter Windows; fällt weg, sobald das Ende bemerkt ist */ _ablage: vc_emu::asciipfad::Ablage }

impl Run {
    fn new(child: Child) -> Run { let grp = own_group(child.id()); Run { child, grp, done: None, _ablage: Default::default() } }
    fn id(&self) -> u32 { self.child.id() }
    /// Wie `Child::try_wait`, meldet das Ende aber erst, wenn auch alle Nachkommen weg sind (ein Wrapper darf nicht vor dem Emulator „enden“)
    fn try_wait(&mut self) -> std::io::Result<Option<std::process::ExitStatus>> {
        if self.done.is_none() { self.done = self.child.try_wait()?; }
        match self.done {
            // mit dem Ende kommt Gespeichertes sofort an den echten Ort (Kopie unter Windows) und die Ablage verschwindet
            Some(st) if !self.group_alive() => { self._ablage = Default::default(); Ok(Some(st)) }
            _ => Ok(None),
        }
    }
    fn group_alive(&self) -> bool { self.grp.map_or(false, group_alive) }
}

/// Setzt den Prozess beim Start in eine eigene Prozessgruppe (Unix), damit sich der ganze Baum gezielt beenden lässt, ohne die Gruppe der IDE zu treffen
pub fn isolate(cmd: &mut std::process::Command) -> &mut std::process::Command {
    #[cfg(unix)] { use std::os::unix::process::CommandExt; cmd.process_group(0); }
    cmd
}

#[cfg(unix)]
fn own_group(pid: u32) -> Option<i32> { let p = pid as i32; (unsafe { libc::getpgid(p) } == p).then_some(p) }
#[cfg(not(unix))]
fn own_group(_pid: u32) -> Option<i32> { None }

#[cfg(unix)]
fn group_alive(g: i32) -> bool {
    // kill(-g, 0) gelingt, solange irgendein Mitglied (auch ein Zombie) da ist; Zombies zählen nicht als lebendig
    if unsafe { libc::kill(-g, 0) } != 0 { return false; }
    members(g).iter().any(|(_, st)| !st.starts_with('Z'))
}
#[cfg(not(unix))]
fn group_alive(_g: i32) -> bool { false }

/// `(pid, ppid, pgid, state)` aller Prozesse (`ps`)
#[cfg(unix)]
fn ps_all() -> Vec<(i32, i32, i32, String)> {
    let Ok(o) = std::process::Command::new("ps").args(["-A", "-o", "pid=,ppid=,pgid=,stat="]).stdin(std::process::Stdio::null()).stderr(std::process::Stdio::null()).output() else { return vec![] };
    String::from_utf8_lossy(&o.stdout).lines().filter_map(|l| { let mut f = l.split_whitespace(); Some((f.next()?.parse().ok()?, f.next()?.parse().ok()?, f.next()?.parse().ok()?, f.next()?.to_string())) }).collect()
}
#[cfg(unix)]
fn members(g: i32) -> Vec<(i32, String)> { ps_all().into_iter().filter(|p| p.2 == g).map(|p| (p.0, p.3)).collect() }

/// Alle Nachkommen von `root` (ohne `root`) und, falls `grp` gesetzt ist, alle Mitglieder der Gruppe
#[cfg(unix)]
fn tree(root: i32, grp: Option<i32>) -> Vec<i32> {
    let all = ps_all();
    let mut out: Vec<i32> = vec![root];
    let mut i = 0;
    while i < out.len() { let p = out[i]; for q in &all { if q.1 == p && !out.contains(&q.0) { out.push(q.0); } } i += 1; }
    if let Some(g) = grp { for q in &all { if q.2 == g && !out.contains(&q.0) { out.push(q.0); } } }
    out
}

/// Beendet den Emulator samt aller Nachkommen: erst SIGTERM, nach kurzer Frist SIGKILL
fn kill(mut r: Run) {
    #[cfg(unix)]
    {
        // Baum merken, solange die Eltern-Kind-Kette noch besteht (ein beendeter Wrapper hängt seine Kinder an Prozess 1)
        let pids = tree(r.child.id() as i32, r.grp);
        for p in &pids { unsafe { libc::kill(*p, libc::SIGTERM); } }
        let t0 = std::time::Instant::now();
        while t0.elapsed() < std::time::Duration::from_millis(1500) {
            let _ = r.child.try_wait();
            if pids.iter().all(|p| unsafe { libc::kill(*p, 0) } != 0 || zombie(*p)) { break; }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        for p in &pids { unsafe { libc::kill(*p, libc::SIGKILL); } }
        if let Some(g) = r.grp { unsafe { libc::kill(-g, libc::SIGKILL); } }
    }
    #[cfg(windows)]
    { let _ = std::process::Command::new("taskkill").args(["/T", "/F", "/PID", &r.child.id().to_string()]).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status(); }
    let _ = r.child.kill(); let _ = r.child.wait();
}
/// Einen mit [`isolate`] gestarteten Prozess samt Nachkommen beenden, ohne den laufenden Emulator der IDE anzutasten
pub(crate) fn beenden(child: Child) { kill(Run::new(child)) }

#[cfg(unix)]
fn zombie(p: i32) -> bool { ps_all().iter().any(|q| q.0 == p && q.3.starts_with('Z')) }

/// Beendet den zuletzt gestarteten Emulator (falls er noch läuft); liefert, ob einer beendet wurde.
pub fn stop_running() -> bool {
    GENERATION.fetch_add(1, Ordering::SeqCst);        // ein noch startender Xemu verwirft sich selbst
    let old = RUNNING.lock().ok().and_then(|mut g| g.take());
    match old { Some(c) => { kill(c); true } None => false }
}

/// Wie lange nach dem Start ein Ende des Emulators als „sofort beendet“ gilt
const EARLY_EXIT: std::time::Duration = std::time::Duration::from_secs(5);
/// So viele Ausgabezeilen des Emulators bleiben für die Meldung erhalten
const TAIL_LINES: usize = 12;

/// Liest die Ausgabe des Emulators (Standardausgabe und Fehlerausgabe) laufend mit und behält nur die letzten Zeilen
fn pump(mut r: impl std::io::Read + Send + 'static, tail: std::sync::Arc<Mutex<std::collections::VecDeque<String>>>) {
    std::thread::spawn(move || {
        let mut buf = vec![];
        let mut chunk = [0u8; 4096];
        loop {
            match r.read(&mut chunk) { Ok(0) | Err(_) => break, Ok(n) => buf.extend_from_slice(&chunk[..n]) }
            while let Some(i) = buf.iter().position(|b| *b == b'\n') {
                let line = String::from_utf8_lossy(&buf[..i]).trim_end_matches('\r').trim().to_string();
                buf.drain(..=i);
                if line.is_empty() { continue; }
                if let Ok(mut t) = tail.lock() { t.push_back(line); while t.len() > TAIL_LINES { t.pop_front(); } }
            }
            if buf.len() > 64 * 1024 { buf.clear(); }
        }
        let rest = String::from_utf8_lossy(&buf).trim().to_string();
        if !rest.is_empty() { if let Ok(mut t) = tail.lock() { t.push_back(rest); while t.len() > TAIL_LINES { t.pop_front(); } } }
    });
}

/// Startet den Emulator, merkt sich seine Ausgabe und meldet ein Ende kurz nach dem Start (Rückgabewert ungleich 0, z. B. VICE ohne ROM-Dateien):
/// die Meldung (letzte Ausgabezeilen und ein Hinweis) holt [`take_errors`] bzw. [`wait_early_exit`] ab. Ein später Abbruch oder ein vom Nutzer beendeter Emulator bleibt still.
fn spawn_watched(cmd: &str, args: &[String]) -> Result<(), String> { spawn_watched_in(cmd, args, EARLY_EXIT, Default::default()) }

/// Wie [`spawn_watched`] für VICE: unter Windows bekommt es nur ASCII-Pfade
fn spawn_vice(cmd: &str, args: &[String]) -> Result<(), String> {
    let (args, ablage) = vc_emu::asciipfad::fuer_vice(args);
    spawn_watched_in(cmd, &args, EARLY_EXIT, ablage)
}

fn spawn_watched_in(cmd: &str, args: &[String], window: std::time::Duration, ablage: vc_emu::asciipfad::Ablage) -> Result<(), String> {
    let mut command = std::process::Command::new(cmd);
    vc_core::userdirs::kind_isolieren(&mut command);
    let mut child = isolate(command.args(args).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped()))
        .spawn().map_err(|e| vc_i18n::t!("launch-cmd-e", cmd = &cmd, e = &e))?;
    let tail = std::sync::Arc::new(Mutex::new(std::collections::VecDeque::new()));
    if let Some(o) = child.stdout.take() { pump(o, tail.clone()); }
    if let Some(e) = child.stderr.take() { pump(e, tail.clone()); }
    let pid = child.id();
    let raeumen = !ablage.leer();
    register_mit(child, ablage);
    if raeumen { ende_abwarten(pid); }
    std::thread::spawn(move || {
        let t0 = std::time::Instant::now();
        while t0.elapsed() < window {
            let status = {
                let mut g = RUNNING.lock().unwrap_or_else(|e| e.into_inner());
                match g.as_mut() { Some(c) if c.id() == pid => c.try_wait(), _ => return }     // beendet oder ersetzt: nichts melden
            };
            match status {
                Ok(Some(st)) => {
                    if st.success() { return; }
                    std::thread::sleep(std::time::Duration::from_millis(200));      // die Lesefäden die letzten Zeilen holen lassen
                    let code = st.code().map(|c| vc_i18n::t!("launch-rueckgabewert-c", c = &c)).unwrap_or_default();
                    let mut m = vc_i18n::t!("launch-der-emulator-hat-sich-sofort-beendet", code = &code);
                    let lines: Vec<String> = tail.lock().map(|t| t.iter().cloned().collect()).unwrap_or_default();
                    if !lines.is_empty() { m.push_str(&format!("\n{}", vc_i18n::t!("launch-ausgabe-des-emulators"))); for l in lines { m.push_str(&format!("\n  {}", l.chars().take(300).collect::<String>())); } }
                    ASYNC_ERRORS.lock().unwrap_or_else(|e| e.into_inner()).push(m);
                    return;
                }
                Ok(None) => std::thread::sleep(std::time::Duration::from_millis(100)),
                Err(_) => return,
            }
        }
    });
    Ok(())
}

/// Bemerkt das Ende des Emulators auch dann, wenn niemand [`poll_exit`] fragt (Diskette einlegen), damit seine Ablage sofort wegfällt.
/// Der Lauf bleibt angemeldet.
fn ende_abwarten(pid: u32) {
    std::thread::spawn(move || loop {
        {
            let mut g = RUNNING.lock().unwrap_or_else(|e| e.into_inner());
            match g.as_mut() { Some(c) if c.id() == pid => if !matches!(c.try_wait(), Ok(None)) { return }, _ => return }
        }
        std::thread::sleep(std::time::Duration::from_millis(300));
    });
}

/// Wartet bis zu `timeout` auf Meldungen aus Hintergrundstarts (Emulator sofort beendet, Xemu-Start fehlgeschlagen); leer, wenn nichts schiefging
pub fn wait_early_exit(timeout: std::time::Duration) -> Vec<String> {
    let t0 = std::time::Instant::now();
    loop {
        let v = take_errors();
        if !v.is_empty() || t0.elapsed() >= timeout { return v; }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}

/// Merkt sich den gestarteten Emulator; ein noch laufender vorheriger wird beendet (sonst bliebe er ohne Handle zurück und ließe sich nicht mehr beenden)
fn register(c: Child) { register_mit(c, Default::default()) }
fn register_mit(c: Child, ablage: vc_emu::asciipfad::Ablage) { let mut r = Run::new(c); r._ablage = ablage; if let Ok(mut g) = RUNNING.lock() { if let Some(old) = g.take() { kill(old); } *g = Some(r); } else { kill(r); } }

/// Für Tests und Prüfbrücke: einen fremden Prozess als „laufenden Emulator“ anmelden
pub fn adopt(c: Child) { register(c); }

/// Läuft der zuletzt gestartete Emulator noch?
pub fn is_running() -> bool {
    let Ok(mut g) = RUNNING.lock() else { return false };
    match g.as_mut() { Some(c) => matches!(c.try_wait(), Ok(None)), None => false }
}

/// Ist der zuletzt gestartete Emulator von selbst zu Ende gegangen (vom Nutzer beendet, abgestürzt)? Dann wird er abgemeldet und der Rückgabewert geliefert
/// (`Some(Some(code))`, `Some(None)` bei Beendigung durch ein Signal); `None`: läuft noch oder es gibt keinen.
pub fn poll_exit() -> Option<Option<i32>> {
    if IM_ANLAUF_BEENDET.swap(false, Ordering::SeqCst) { return Some(Some(0)); }
    let mut g = RUNNING.lock().ok()?;
    let st = match g.as_mut()?.try_wait() { Ok(Some(st)) => st, _ => return None };
    *g = None;
    Some(st.code())
}

fn which(name: &str, extra: &[&str]) -> Option<String> { vc_emu::find_program(name, extra) }

/// Altirra zum Starten von Atari-Programmen: Pfad aus den Einstellungen oder automatisch gefunden, sofern die Einstellung
/// `default_for_atari` nicht `atari800` verlangt; `None` heißt atari800.
pub fn altirra_choice() -> Option<String> {
    let em = crate::settings::effective().emulator_for("atari8");
    if em.kind != "altirra" || !crate::emulators::enabled("altirra") { return None; }
    em.path.or_else(|| detect("altirra"))
}

/// Programm eines aufgelösten Emulators: Pfad aus den Einstellungen, sonst Suche (PATH und übliche Ordner)
pub(crate) fn resolve(em: &crate::targets::ResolvedEmu, extra: &[&str]) -> Option<String> { em.path.clone().or_else(|| which(&em.kind, extra)) }

/// Pfad, den die automatische Suche für `kind` (`x64sc`, `x128`, `xplus4`, `xvic`, `atari800`, `xemu`) findet – ohne Einstellungen (für die Anzeige im Einstellungsdialog)
pub fn detect(kind: &str) -> Option<String> {
    // gewählte Version, dann System (PATH, Programmordner), zuletzt die von VintageCoder portabel installierte Version
    detect_in(kind, vc_emu::find_program)
}

/// Wie `detect`, aber nur, was das System selbst bietet (PATH, übliche Programmordner), ohne die portablen Installationen
pub fn detect_system(kind: &str) -> Option<String> {
    detect_in(kind, vc_emu::find_program_system)
}

fn detect_in(kind: &str, which: fn(&str, &[&str]) -> Option<String>) -> Option<String> {
    if !crate::emulators::enabled(kind) { return None; }     // Anbindung nicht im Release gewählt: nichts finden
    // Programmnamen, Suchordner und Umgebungsvariable stehen im Emulator-Katalog (`data/emulators/catalog.json`, Feld `detect`)
    crate::emulators::detect_by(kind, which)
}

/// Videonorm des Atari-Targets aus der Projektdatei im Ordner `root` (Standard: pal)
pub fn atari_variant(root: &Path) -> String {
    let found = std::fs::read_dir(root).ok().and_then(|rd| rd.flatten().map(|e| e.path()).find(|p| p.extension().map_or(false, |e| e == "vcprj")));
    let meta = found.and_then(|p| std::fs::read_to_string(p).ok()).and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok());
    meta.and_then(|m| m["targets"].as_array().and_then(|t| t.iter().find(|x| x["system"] == "atari8").and_then(|x| x["variant"].as_str().map(String::from)))).unwrap_or_else(|| "pal".into())
}

/// Startet `path` (absoluter Pfad des Artefakts) für `target`; liefert die Kommandozeile
/// VICE-Argument für ein VC-20-Modulabbild (Endung `a0`, `20`, `40`, `60`, `b0` = Speicherblock), sonst `None`
pub fn vic20_cart_arg(path: &Path) -> Option<[String; 2]> {
    let flag = match path.extension()?.to_str()?.to_ascii_lowercase().as_str() { "a0" => "-cartA", "20" => "-cart2", "40" => "-cart4", "60" => "-cart6", "b0" => "-cartB", _ => return None };
    Some([flag.into(), path.to_string_lossy().into_owned()])
}

/// Emulator-Argumente, die vom Projekt abhängen: C16 → `-model c16`, VC-20 → `-memory <Ausbau>` (Einstellung `memory` des Targets in der Projektdatei)
pub fn project_args(data: &Path, root: &Path, target: &str) -> Vec<String> {
    if target == "c16" { return vec!["-model".into(), "c16".into()]; }
    if target != "vic20" { return vec![]; }
    let Ok(mut t) = vc_target::load_target(data, target) else { return vec![] };
    if t.apply_memory(crate::projfile::target_setting(root, target, "memory").as_deref()).is_err() { return vec![]; }
    let id = crate::projfile::target_setting(root, target, "memory").filter(|m| t.memory.iter().any(|c| &c.id == m)).or(t.memory_default.clone());
    t.memory.iter().find(|c| Some(&c.id) == id.as_ref()).filter(|c| !c.vice.is_empty()).map(|c| vec!["-memory".into(), c.vice.clone()]).unwrap_or_default()
}

/// Projektordner zu einer Datei: der nächste Ordner darüber mit einer Projektdatei, sonst der Ordner der Datei
pub fn project_root_of(path: &Path) -> std::path::PathBuf {
    let mut d = path.parent();
    while let Some(x) = d { if crate::projfile::find(x).is_some() { return x.to_path_buf(); } d = x.parent(); }
    path.parent().map(Path::to_path_buf).unwrap_or_default()
}

/// Art des Emulators, in dem [`spawn`] ein Programm für `target` startet: MEGA65 → Xemu, Atari → Altirra (wenn gewählt und gefunden) sonst
/// atari800, alle anderen Systeme → der VICE des Systems. Der Start richtet sich nach dem Ziel des Baus (Issue #24: falsches Ziel = falscher Emulator).
pub fn start_kind(settings: &crate::settings::Settings, target: &str, altirra: bool) -> String {
    match target {
        "atari8" => if altirra { "altirra" } else { "atari800" }.to_string(),
        "mega65" => "xemu".to_string(),
        _ => settings.vice_for(target).kind,
    }
}

/// Was der letzte Bau über das zu startende Programm weiß (für den Start von der Startdiskette)
#[derive(Clone, Copy, Debug)]
pub struct Herkunft<'a> {
    /// Quelldatei, relativ zum Projekt
    pub rel: &'a str,
    /// Der Bau hat die Disketten des Projekts neu geschrieben (sonst liegt höchstens ein altes Abbild da)
    pub disk_neu: bool,
}

/// Startdiskette des Projekts zum Programm
pub struct Startdiskette {
    pub root: std::path::PathBuf,
    pub pf: crate::projfile::ProjectFile,
    /// Abbilddatei, relativ zum Projekt
    pub rel: String,
    /// Abbilddatei, absolut
    pub image: std::path::PathBuf,
    pub format: String,
}

/// Startdiskette zum Programm `programm`. `Ok(None)`: das Projekt hat keine (oder ist ein Turbo-BASIC-Projekt, das seinen eigenen
/// Weg geht, oder das Programm ist ein Modul). `Err`: es hat eine, sie lässt sich aber nicht verwenden (Hinweis für die Ausgabe).
pub fn startdiskette(programm: &Path, h: Herkunft) -> Result<Option<Startdiskette>, String> {
    if !programm.extension().is_some_and(|e| ["prg", "xex", "bas"].iter().any(|x| e.eq_ignore_ascii_case(x))) { return Ok(None); }
    let root = project_root_of(programm);
    let Some(pf) = crate::projfile::find(&root).and_then(|f| crate::projfile::ProjectFile::load(&f).ok()) else { return Ok(None) };
    if crate::turbo::is_turbo_project(&pf) { return Ok(None); }
    let Some(d) = pf.all_disks().next() else { return Ok(None) };
    let (rel, format) = (crate::projfile::disk_file(&root, d), d.format.clone());
    let image = match crate::safepath::resolve(&root, &rel) { Ok(p) if h.disk_neu && p.is_file() => ohne_praefix(&p), _ => return Err(vc_i18n::t!("launch-startdiskette-nicht-geschrieben", f = &rel).to_string()) };
    Ok(Some(Startdiskette { root, pf, rel, image, format }))
}

/// VICE: Argumente anstelle von `-autostart <programm>`, mit denen es das Programm von der Startdiskette lädt und startet. Steht es
/// nicht an erster Stelle, wird es beim Namen genannt (`-autostart abbild:name`). Steht es gar nicht auf der Diskette, lädt VICE es
/// direkt in den Speicher, die Diskette liegt zum Nachladen in Laufwerk 8, und ein Hinweis sagt das. `Err`: die Diskette passt nicht.
pub fn vice_von_diskette(d: &Startdiskette, target: &str, programm: &Path, h: Herkunft) -> Result<(Vec<String>, Option<String>), String> {
    if !matches!(target, "c64" | "c128" | "plus4" | "c16" | "vic20") { return Err(vc_i18n::t!("launch-startdiskette-nicht-hier", f = &d.rel, e = target.to_uppercase()).to_string()); }
    if !matches!(d.format.as_str(), "d64" | "d71" | "d81") { return Err(vc_i18n::t!("launch-startdiskette-format", f = &d.rel).to_string()); }
    let datei = programm.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let inhalt = crate::diskimage::Image::open(&d.image)?;
    let eintrag = d.pf.name_auf_startdiskette(h.rel, &Path::new("build").join(&datei).to_string_lossy()).filter(|(_, prg)| *prg)
        .and_then(|(name, _)| inhalt.entries.iter().position(|e| e.name == name))
        .and_then(|nr| if nr == 0 { Some(String::new()) } else { vice_name(&inhalt, nr).map(|n| format!(":{n}")) });
    let mut a: Vec<String> = match d.format.as_str() { "d71" => vec!["-drive8type".into(), "1571".into()], "d81" => vec!["-drive8type".into(), "1581".into()], _ => vec![] };
    let img = d.image.to_string_lossy().into_owned();
    Ok(match eintrag {
        Some(zusatz) => { a.extend(["-autostart".into(), format!("{img}{zusatz}")]); (a, None) }
        None => {
            a.extend(["-8".into(), img, "-autostartprgmode".into(), "1".into(), "-autostart".into(), ohne_praefix(programm).to_string_lossy().into_owned()]);
            (a, Some(vc_i18n::t!("launch-startdiskette-ohne-programm", f = &d.rel, p = h.rel).to_string()))
        }
    })
}

/// Name für `-autostart abbild:name`: VICE übersetzt ASCII nach PETSCII, daher klein geschrieben; Zeichen, bei denen das nicht
/// sicher gelingt, werden zum Platzhalter `?`. `None`, wenn damit zuerst eine andere Datei gemeint wäre.
fn vice_name(inhalt: &crate::diskimage::Image, nr: usize) -> Option<String> {
    let muster: String = inhalt.entries[nr].name.chars().map(|c| if c.is_ascii_alphanumeric() || matches!(c, ' ' | '-' | '.') { c.to_ascii_lowercase() } else { '?' }).collect();
    let passt = |n: &str| n.chars().count() == muster.chars().count() && n.chars().zip(muster.chars()).all(|(a, m)| m == '?' || a.to_ascii_lowercase() == m);
    (inhalt.entries.iter().position(|e| passt(&e.name)) == Some(nr)).then_some(muster)
}

/// Startet `path` (absoluter Pfad des Artefakts) für `target`; `extra` = Argumente aus [`project_args`]; liefert die Kommandozeile
pub fn spawn(path: &Path, target: &str, atari_variant: &str, extra: &[String]) -> Result<String, String> { spawn_von(path, target, atari_variant, extra, None) }

/// Wie [`spawn`]; mit `herkunft` (F5) startet VICE ein Disketten-Projekt von der Startdiskette, atari800 bekommt sie in D1:
pub fn spawn_von(path: &Path, target: &str, atari_variant: &str, extra: &[String], herkunft: Option<Herkunft>) -> Result<String, String> {
    let path = &ohne_praefix(path);
    stop_running();
    let generation = GENERATION.load(Ordering::SeqCst);
    // Reste eines früheren Starts gehören nicht zu diesem
    let _ = take_errors(); IM_ANLAUF_BEENDET.store(false, Ordering::SeqCst);
    // Windows: der Artefaktpfad kommt als `<Projekt>\build/x.xex`; Altirra liest ein "/" als Schalter ("Cannot open file …\build"), daher einheitlich mit "\"
    #[cfg(windows)]
    let path_native: std::path::PathBuf = path.components().collect();
    #[cfg(windows)]
    let path = path_native.as_path();
    let rel = path.to_string_lossy().into_owned();
        // Atari: Altirra (Windows) ist der Standard, wenn gefunden; sonst atari800 (Einstellung `default_for_atari` kann das ändern)
        let settings = crate::settings::effective();
        let ctx = crate::args::ArgCtx::from_launch(&project_root_of(path), path, target, atari_variant);
        let altirra = if target == "atari8" { altirra_choice() } else { None };
        let vice = settings.vice_for(target);
        // abgewählte Anbindung: kein Start (Altirra ist hier schon ausgeschlossen, siehe `altirra_choice`)
        if altirra.is_none() { crate::emulators::require(&start_kind(&settings, target, false))?; }
        let (cmd, args): (String, Vec<String>) = match target {
            "atari8" if altirra.is_some() => {
                let pal = if atari_variant == "ntsc" { "/ntsc" } else { "/pal" };
                let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
                let mut a: Vec<String> = vec!["/tempprofile".into(), "/defprofile:xl".into(), pal.into()];
                match ext.as_str() {
                    "car" | "rom" => a.extend(["/nobasic".into(), "/cart".into(), rel.clone()]),
                    "bas" => a.extend(["/basic".into(), "/runbas".into(), rel.clone()]),
                    _ => a.extend(["/nobasic".into(), "/run".into(), rel.clone()]),
                }
                (altirra.clone().unwrap_or_default(), a)
            }
            "atari8" => (resolve(&settings.emulator_of_kind("atari8", "atari800"), &[]).ok_or_else(|| vc_i18n::t!("launch-atari800-nicht-gefunden-p1-oder-pfad", p1 = vc_emu::install_hint("atari800")))?,
                         if path.extension().map_or(false, |e| e.eq_ignore_ascii_case("car") || e.eq_ignore_ascii_case("rom")) { vec!["-xl".into(), (if atari_variant.to_string() == "ntsc" { "-ntsc" } else { "-pal" }).into(), "-nobasic".into(), "-cart".into(), path.to_string_lossy().into_owned()] } else { vec!["-xl".into(), (if atari_variant.to_string() == "ntsc" { "-ntsc" } else { "-pal" }).into(), "-nobasic".into(), "-run".into(), path.to_string_lossy().into_owned()] }),
            "mega65" => {
                // Open-ROMs-BASIC versteht `RUN"*"` nicht (Autoload von Diskette scheitert): Xemu starten, das Programm über den Monitor laden
                // und am SYS-Ziel losrennen lassen; der Monitor-Thread beendet sich danach, Xemu läuft weiter.
                let prg = std::fs::read(path).map_err(|e| vc_i18n::t!("launch-rel-e", rel = &rel, e = &e))?;
                let xemu = settings.emulator_for("mega65");
                let rplan = crate::roms::plan("xemu", &crate::roms::store(Some(&project_root_of(path)), Some(&xemu)), &[]);
                if let Some(e) = rplan.error.clone() { return Err(e); }
                let rom = rplan.xemu_rom.clone().map(|p| p.to_string_lossy().into_owned()).ok_or(vc_i18n::t!("launch-mega65-rom-nicht-gefunden"))?;
                let rom_lines = rplan.lines();
                let load = prg.get(0).copied().unwrap_or(1) as u16 | (prg.get(1).copied().unwrap_or(0x20) as u16) << 8;
                let entry = crate::debug::sys_target(&prg).unwrap_or(load);
                let mit_run = vc_emu::xemu_startet_mit_run(&rom, load, entry);
                let laedt_selbst = xemu_laedt_selbst(cfg!(windows), cfg!(target_os = "macos"), load, mit_run);
                // `-prg` startet mit den Open-ROMs kein Programm mit SYS-Zeile: dann wie auf macOS laden und anspringen, ohne anzuhalten
                let im_lauf = cfg!(target_os = "macos") || (load == 0x2001 && !mit_run);
                let mut xargs = xemu.launch_args(&ctx)?;
                if laedt_selbst { xargs.extend(["-prg".to_string(), path.to_string_lossy().into_owned(), "-prgmode".to_string(), "65".to_string()]); }
                let xexe = xemu.path.clone();
                STARTET.fetch_add(1, Ordering::SeqCst);
                std::thread::spawn(move || {
                    let r = vc_emu::Mega65::launch_xemu_pruefend(xexe.as_deref(), &rom, &xargs).and_then(|mut m| {
                        if !laedt_selbst {
                            let geladen = if im_lauf { m.start_im_lauf(&prg, entry) } else { use vc_emu::Backend; m.load_prg(&prg, entry).and_then(|_| m.cont()) };
                            if let Err(e) = geladen { return Err(if m.ordentlich_beendet() { vc_emu::XemuStart::Geschlossen(e) } else { vc_emu::XemuStart::Fehler(e) }); }
                        }
                        let child = m.take_child(); std::mem::forget(m); Ok(child)   // forget: Drop würde den Monitor-Dialog stören
                    });
                    anlauf_ende(r, generation);
                    STARTET.fetch_sub(1, Ordering::SeqCst);
                });
                let diskette = match herkunft.map(|h| startdiskette(path, h)) { Some(Ok(Some(d))) => Some(vc_i18n::t!("launch-startdiskette-nicht-hier", f = &d.rel, e = "Xemu").to_string()), Some(Err(h)) => Some(h), _ => None };
                let rom_lines: Vec<String> = rom_lines.into_iter().chain(diskette).chain(laufwerke_fuer(path, target, "Xemu").hinweise).collect();
                // ab $2001 startet BASIC das Programm selbst (`RUN`), sonst gilt die Einstiegsadresse
                return Ok(with_lines(if laedt_selbst { vc_i18n::t!("launch-xemu-programm-wird-mit-prg-im").to_string() }
                    else if mit_run { vc_i18n::t!("launch-xemu-programm-mit-run").to_string() }
                    else { vc_i18n::t!("launch-xemu-programm-wird-ueber-den-monitor", entry = format!("{:04X}", entry)).to_string() }, &rom_lines));
            }
            _ => { let prog = vice.kind.as_str(); (resolve(&vice, &crate::emulators::search_dirs(&vice.kind).iter().map(String::as_str).collect::<Vec<_>>()).ok_or(vc_i18n::t!("launch-prog-vice-nicht-gefunden", prog = &prog))?,
                  if let Some(a) = vic20_cart_arg(path).filter(|_| target == "vic20") { a.to_vec() } else if path.extension().map_or(false, |e| e.eq_ignore_ascii_case("crt")) { vec!["-cartcrt".into(), path.to_string_lossy().into_owned()] } else { vec!["-autostart".into(), path.to_string_lossy().into_owned()] }) }
        };
        // zusätzliche Argumente und ROM aus den Einstellungen
        let mut args = args;
        let mut rom_lines: Vec<String> = vec![];
        if altirra.is_some() { rom_lines = crate::roms::plan("altirra", &crate::roms::store(None, None), &[]).lines(); args.extend(settings.emulator_for("atari8").launch_args(&ctx)?); }
        else if target == "atari8" {
            let a8 = settings.emulator_of_kind("atari8", "atari800");
            let user = a8.launch_args(&ctx)?;
            let rp = crate::roms::plan("atari800", &crate::roms::store(Some(&project_root_of(path)), Some(&a8)), &user);
            rom_lines = rp.lines();
            args.extend(rp.args); args.extend(user);
        } else {
            let user = vice.launch_args(&ctx)?;
            let rp = crate::roms::plan(&vice.kind, &crate::roms::store(Some(&project_root_of(path)), Some(&vice)), &user);
            rom_lines = rp.lines();
            args.extend(rp.args); args.extend(extra.iter().cloned()); args.extend(user);
        }
        let lw = laufwerke_fuer(path, target, if altirra.is_some() { "Altirra" } else if target == "atari8" { "atari800" } else { "vice" });
        args.splice(0..0, lw.vor);
        let mut nach = lw.nach;
        // Startdiskette (F5): VICE lädt von ihr, atari800 bekommt sie in D1: (die gebaute ATR ist nicht bootfähig, gestartet wird weiter das Programm)
        if let Some(h) = herkunft {
            match startdiskette(path, h) {
                Ok(Some(d)) if target != "atari8" => match vice_von_diskette(&d, target, path, h) {
                    Ok((neu, hinweis)) => {
                        if let Some(i) = args.iter().position(|a| a == "-autostart") { args.splice(i..i + 2, neu); }
                        rom_lines.extend(hinweis);
                    }
                    Err(hinweis) => rom_lines.push(hinweis),
                },
                Ok(Some(d)) if altirra.is_some() => rom_lines.push(vc_i18n::t!("launch-startdiskette-nicht-hier", f = &d.rel, e = "Altirra").to_string()),
                Ok(Some(d)) if d.format != "atr" => rom_lines.push(vc_i18n::t!("launch-startdiskette-format", f = &d.rel).to_string()),
                Ok(Some(d)) => {
                    // mit weiteren Laufwerken steht sie schon vorn in `nach`
                    if nach.is_empty() { nach.push(d.image.to_string_lossy().into_owned()); }
                    rom_lines.push(vc_i18n::t!("launch-startdiskette-atari", f = &d.rel).to_string());
                }
                Ok(None) => {}
                Err(hinweis) => rom_lines.push(hinweis),
            }
        }
        args.extend(nach);
        rom_lines.extend(lw.hinweise);
        if matches!(target, "atari8" | "mega65") { spawn_watched(&cmd, &args)?; } else { spawn_vice(&cmd, &args)?; }
    Ok(with_lines(vc_i18n::t!("launch-cmd-p2", cmd = &cmd, p2 = args.join(" ")), &rom_lines))
}

/// Zusätze zum Start, wenn weitere Disketten ein Laufwerk haben
#[derive(Debug, Default, PartialEq)]
pub struct Laufwerke {
    /// Argumente vor denen des Programms (VICE)
    pub vor: Vec<String>,
    /// Argumente ganz am Ende (atari800: Abbilder in Laufwerksreihenfolge)
    pub nach: Vec<String>,
    pub hinweise: Vec<String>,
}

/// Disketten, die beim Start eingelegt werden. Ohne eine weitere Diskette mit Laufwerk bleibt der Start unverändert; sonst kommt die
/// Startdiskette in Laufwerk 8 bzw. D1: und jede weitere in ihr Laufwerk. `emulator`: `vice`, `atari800` oder die Anzeige eines
/// Emulators/Geräts, das das nicht kann. Was nicht eingelegt wird, steht in `hinweise` (nie stillschweigend weglassen).
pub fn laufwerke(root: &Path, pf: &crate::projfile::ProjectFile, target: &str, emulator: &str, programm: &Path) -> Laufwerke {
    let mut out = Laufwerke::default();
    if !pf.all_disks().skip(1).any(|d| d.drive != 0) { return out; }
    let vice = emulator == "vice" && matches!(target, "c64" | "c128" | "plus4" | "c16" | "vic20");
    let atari = emulator == "atari800" && target == "atari8";
    if !vice && !atari { out.hinweise.push(vc_i18n::t!("launch-laufwerke-nicht-moeglich", e = if emulator == "vice" { target } else { emulator }).to_string()); return out; }
    let name = |n: u8| if atari { format!("D{}:", n - 7) } else { n.to_string() };
    // (Laufwerk, Abbild, Format) in Laufwerksreihenfolge
    let mut liste: Vec<(u8, String, &str)> = pf.all_disks().enumerate().filter(|(i, d)| *i == 0 || crate::projfile::LAUFWERKE.contains(&d.drive))
        .map(|(i, d)| (if i == 0 { 8 } else { d.drive }, crate::projfile::disk_file_nr(root, d, i), d.format.as_str())).collect();
    liste.sort_by_key(|l| l.0);
    let mut frei = 8;
    for (n, rel, format) in liste {
        let pfad = match crate::safepath::resolve(root, &rel) { Ok(p) if p.is_file() => ohne_praefix(&p), _ => { out.hinweise.push(vc_i18n::t!("launch-laufwerk-abbild-fehlt", f = &rel, n = name(n)).to_string()); continue; } };
        if (format == "atr") != atari { out.hinweise.push(vc_i18n::t!("launch-laufwerk-format", f = &rel, n = name(n)).to_string()); continue; }
        let img = pfad.to_string_lossy().into_owned();
        if atari {
            // atari800 vergibt D1:, D2: … in der Reihenfolge der Dateinamen: eine Lücke lässt sich nicht ausdrücken
            if n != frei { out.hinweise.push(vc_i18n::t!("launch-laufwerk-luecke", f = &rel, n = name(n), frei = name(frei)).to_string()); continue; }
            out.nach.push(img); frei += 1;
        } else {
            let typ = match format { "d71" => "1571", "d81" => "1581", _ => "1541" };
            out.vor.extend([format!("-drive{n}type"), typ.to_string(), format!("-{n}"), img]);
        }
    }
    // VICE legt beim Autostart eines PRG sonst ein eigenes Abbild in Laufwerk 8 (autostartprgmode 2): Programm direkt in den Speicher laden
    if out.vor.iter().any(|a| a == "-8") && programm.extension().is_some_and(|e| e.eq_ignore_ascii_case("prg")) { out.vor.extend(["-autostartprgmode".to_string(), "1".to_string()]); }
    out
}

/// [`laufwerke`] für das Projekt, zu dem `programm` gehört
pub fn laufwerke_fuer(programm: &Path, target: &str, emulator: &str) -> Laufwerke {
    let root = project_root_of(programm);
    match crate::projfile::find(&root).and_then(|f| crate::projfile::ProjectFile::load(&f).ok()) { Some(pf) => laufwerke(&root, &pf, target, emulator, programm), None => Laufwerke::default() }
}

/// Meldung des Starts um die ROM-Zeilen (gewählte ROMs mit Herkunft, Warnungen) ergänzen
fn with_lines(head: String, lines: &[String]) -> String {
    if lines.is_empty() { head } else { format!("{head}\n{}", lines.join("\n")) }
}

/// Legt ein Diskettenimage im Standard-Emulator des Systems ein (Laufwerk 8 bei VICE, Laufwerk 1 bei atari800/Altirra) und startet ihn; ein
/// früher gestarteter Emulator wird beendet. Es wird nichts geladen: bei Commodore tippt man `LOAD"*",8,1`, der Atari bootet die Diskette selbst.
pub fn insert_disk(image: &Path, target: &str, atari_variant: &str) -> Result<String, String> {
    if target == "mega65" { return Err(vc_i18n::t!("launch-mega65-einlegen-im-emulator-ist-noch").into()); }
    let (cmd, args) = insert_disk_command(image, target, atari_variant)?;
    stop_running();
    if target == "atari8" { spawn_watched(&cmd, &args)?; } else { spawn_vice(&cmd, &args)?; }
    Ok(vc_i18n::t!("launch-cmd-p2", cmd = &cmd, p2 = args.join(" ")))
}

/// Programm und Argumente, mit denen [`insert_disk`] den Emulator startet (ohne ihn zu starten; für Tests und Anzeige).
/// Atari: atari800 mit `-xl -pal|-ntsc -nobasic` und dem Abbild als Laufwerk 1; Altirra (Windows, wenn gewählt): `/nobasic /disk <Abbild>`.
/// Der Altirra-Start mit einer Turbo-BASIC-Diskette ist noch nicht gemessen (zu prüfen in einer Windows-Sitzung).
pub fn insert_disk_command(image: &Path, target: &str, atari_variant: &str) -> Result<(String, Vec<String>), String> {
    let image = &ohne_praefix(image);
    if target == "mega65" { return Err(vc_i18n::t!("launch-mega65-einlegen-im-emulator-ist-noch").into()); }
    let settings = crate::settings::effective();
    let img = image.to_string_lossy().into_owned();
    let ctx = crate::args::ArgCtx::from_launch(&project_root_of(image), image, target, atari_variant);
    let (cmd, mut args): (String, Vec<String>) = if target == "atari8" {
        if let Some(a) = altirra_choice() {
            let mut v = vec!["/tempprofile".into(), "/defprofile:xl".into(), (if atari_variant == "ntsc" { "/ntsc" } else { "/pal" }).into(), "/nobasic".into(), "/disk".into(), img];
            v.extend(settings.emulator_for("atari8").launch_args(&ctx)?);
            (a, v)
        } else {
            crate::emulators::require("atari800")?;
            let a8 = settings.emulator_of_kind("atari8", "atari800");
            let prog = resolve(&a8, &[]).ok_or_else(|| vc_i18n::t!("launch-atari800-nicht-gefunden-p1-oder-pfad", p1 = vc_emu::install_hint("atari800")))?;
            let mut v: Vec<String> = vec!["-xl".into(), (if atari_variant == "ntsc" { "-ntsc" } else { "-pal" }).into(), "-nobasic".into()];
            let user = a8.launch_args(&ctx)?;
            v.extend(crate::roms::plan("atari800", &crate::roms::store(Some(&project_root_of(image)), Some(&a8)), &user).args);
            v.extend(user);
            v.push(img);       // ein Imagename ohne Schalter wird in Laufwerk 1 gelegt und gebootet
            (prog, v)
        }
    } else {
        let vice = settings.vice_for(target);
        crate::emulators::require(&vice.kind)?;
        let prog = resolve(&vice, &crate::emulators::search_dirs(&vice.kind).iter().map(String::as_str).collect::<Vec<_>>()).ok_or(vc_i18n::t!("launch-p1-vice-nicht-gefunden", p1 = &vice.kind))?;
        let mut v: Vec<String> = vec!["-8".into(), img];
        let user = vice.launch_args(&ctx)?;
        v.extend(crate::roms::plan(&vice.kind, &crate::roms::store(Some(&project_root_of(image)), Some(&vice)), &user).args);
        v.extend(user);
        (prog, v)
    };
    args.retain(|a| !a.is_empty());
    Ok((cmd, args))
}

/// Startet `path` auf einer echten Maschine aus den Einstellungen: Ultimate 64 (REST: Reset, Laden, RUN) bzw. MEGA65 (Monitor über die serielle Schnittstelle).
pub fn run_on_machine(m: &crate::settings::Machine, path: &Path, target: &str) -> Result<String, String> {
    let path = &ohne_praefix(path);
    crate::emulators::require_device(&m.kind)?;
    stop_running();
    let prg = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    match m.kind.as_str() {
        "ultimate64" => {
            if target != "c64" { return Err(vc_i18n::t!("launch-die-ultimate-hardware-spielt-nur-c64").into()); }
            let ext = path.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
            if ext != "prg" && ext != "crt" { return Err(vc_i18n::t!("launch-auf-der-ultimate-lassen-sich-nur").into()); }
            let mut u = vc_emu::Ultimate64::connect(m.host.trim(), Some(m.password.as_str()))?;
            let who = if m.name.is_empty() { &m.host } else { &m.name };
            if ext == "crt" {
                // Ein Modul startet immer mit Reset und läuft sofort (run_crt); „nur laden“ gibt es dafür nicht
                u.run_crt(&prg)?;
                return Ok(vc_i18n::t!("launch-who-modul-gestartet-p2-bytes", who = &who, p2 = prg.len()));
            }
            if m.reset_before { u.reset()?; }
            if m.run_after { u.run_prg(&prg)?; } else { u.load_prg(&prg)?; }
            Ok(if m.run_after { vc_i18n::t!("launch-who-programm-gestartet-p2-bytes", who = &who, p2 = prg.len()) } else { vc_i18n::t!("launch-who-programm-geladen-p2-bytes", who = &who, p2 = prg.len()) })
        }
        "mega65" => {
            if target != "mega65" { return Err(vc_i18n::t!("launch-die-mega65-hardware-spielt-nur-mega65").into()); }
            // Ethernet (etherload / mega65_ftp), UNGEPRÜFT: eine Diskette wird kopiert und eingebunden, ein Programm geladen und gestartet
            if m.link_for(crate::mega65net::Action::Start) == crate::mega65net::Link::Eth {
                let ext = path.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
                return if ext == "d81" { crate::mega65net::copy_and_mount(m, path) } else { crate::mega65net::start(m, path) };
            }
            // über USB gibt es nur Programme; ein Abbild würde sonst wie ein Programm in den Speicher geladen
            if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("d81") || e.eq_ignore_ascii_case("d64")) { return Err(vc_i18n::t!("launch-eine-diskette-laesst-sich-nur-ueber").to_string()); }
            let spec = crate::settings::mega65_spec(m)?;
            let mut mm = vc_emu::Mega65::connect(&spec)?;
            let load = prg.get(0).copied().unwrap_or(1) as u16 | (prg.get(1).copied().unwrap_or(0x20) as u16) << 8;
            let entry = crate::debug::sys_target(&prg).unwrap_or(load);
            let start = { use vc_emu::Backend; mm.load_prg(&prg, entry)?; if m.run_after { mm.cont() } else { Ok(()) } };
            mm.detach();   // nichts mehr senden und die Schnittstelle freigeben (unter Windows ist sie exklusiv)
            start?;
            let wer = if m.name.is_empty() { &m.device } else { &m.name };
            Ok(if m.run_after { vc_i18n::t!("launch-p1-programm-gestartet-start-bei-entry", p1 = wer, entry = format!("{:04X}", entry)) } else { vc_i18n::t!("launch-p1-programm-geladen-start-bei-entry", p1 = wer, entry = format!("{:04X}", entry)) })
        }
        k => Err(vc_i18n::t!("launch-unbekannter-maschinentyp-k", k = &k)),
    }
}

/// Wie [`run_on_machine`], meldet aber bei einer MEGA65-Diskette als eigenen Fall, dass auf der SD-Karte eine abweichende Datei
/// gleichen Namens liegt (nichts geschrieben); nach Bestätigung des Nutzers erneut mit deren Namen in `ersetzen` aufrufen.
pub fn run_on_machine_confirmed(m: &crate::settings::Machine, path: &Path, target: &str, ersetzen: Option<&str>) -> Result<String, crate::mega65net::Fehler> {
    let diskette = m.kind == "mega65" && target == "mega65" && m.link_for(crate::mega65net::Action::Start) == crate::mega65net::Link::Eth
        && path.extension().is_some_and(|e| e.eq_ignore_ascii_case("d81"));
    if !diskette { return Ok(run_on_machine(m, path, target)?); }
    crate::emulators::require_device(&m.kind)?;
    stop_running();
    crate::mega65net::copy_and_mount_confirmed(m, &ohne_praefix(path), ersetzen)
}

/// Startet ein Programm von einer Diskette auf einer echten MEGA65 über Ethernet: Diskette auf die SD-Karte kopieren, einbinden, `prg` starten.
/// UNGEPRÜFT (nur gegen Attrappen getestet). Über USB gibt es das nicht. `ersetzen` wie bei [`run_on_machine_confirmed`].
pub fn run_disk_on_machine(m: &crate::settings::Machine, disk: &Path, prg: &Path, target: &str, ersetzen: Option<&str>) -> Result<String, crate::mega65net::Fehler> {
    let (disk, prg) = (&ohne_praefix(disk), &ohne_praefix(prg));
    crate::emulators::require_device(&m.kind)?;
    if m.kind != "mega65" || target != "mega65" { return Err(vc_i18n::t!("launch-diskette-auf-hardware-starten-gibt-es").to_string().into()); }
    if !machine_runs_disks(m) { return Err(vc_i18n::t!("launch-eine-diskette-laesst-sich-nur-ueber").to_string().into()); }
    stop_running();
    crate::mega65net::start_disk(m, disk, prg, ersetzen)
}

/// F5 auf einer echten Maschine: liefert Meldung und Warnungen. Auf einem MEGA65 mit Ethernet geht die Startdiskette des Projekts mit
/// (kopieren, einhängen, Programm starten); sonst wird nur das Programm übertragen und gewarnt.
pub fn start_auf_maschine(m: &crate::settings::Machine, path: &Path, target: &str, herkunft: Herkunft, ersetzen: Option<&str>) -> Result<(String, Vec<String>), crate::mega65net::Fehler> {
    let hinweis = match startdiskette(&ohne_praefix(path), herkunft) {
        Ok(None) => None,
        Err(h) => Some(h),
        Ok(Some(d)) if m.kind != "mega65" || target != "mega65" => Some(vc_i18n::t!("launch-startdiskette-nicht-hier", f = &d.rel, e = m.display_name()).to_string()),
        Ok(Some(d)) if !machine_runs_disks(m) => Some(vc_i18n::t!("launch-startdiskette-nur-programm", f = &d.rel).to_string()),
        Ok(Some(d)) => match crate::mega65net::diskette_moeglich(m, &d.image) {
            Err(grund) => Some(vc_i18n::t!("launch-startdiskette-geht-nicht-mit", f = &d.rel, grund = &grund).to_string()),
            Ok(()) => return Ok((run_disk_on_machine(m, &d.image, path, target, ersetzen)?, vec![])),
        },
    };
    Ok((run_on_machine_confirmed(m, path, target, ersetzen)?, hinweis.into_iter().collect()))
}

/// Kann die Maschine das Programm von einer Diskette starten (MEGA65 mit Ethernet als Startverbindung)?
pub fn machine_runs_disks(m: &crate::settings::Machine) -> bool {
    m.kind == "mega65" && m.link_for(crate::mega65net::Action::Start) == crate::mega65net::Link::Eth && m.link_for(crate::mega65net::Action::Copy) == crate::mega65net::Link::Eth
}

/// Lädt und startet Xemu das Programm selbst (`-prg`, C65-Modus), statt dass wir es über den Monitor hineinschreiben?
///
/// Windows: ja, denn das Laden über den Monitor startet dort mit dem Original-ROM nicht (bei `$2000`-`$7FFF` liegt das ROM-BASIC darüber).
/// Ausnahme ist ein Programm ab `$2001`, das nicht mit `RUN` starten kann (Open-ROMs mit SYS-Zeile). macOS: nur wo `RUN` starten muss,
/// denn Xemu stürzt dort beim Fortsetzen nach dem Anhalten ab.
fn xemu_laedt_selbst(windows: bool, macos: bool, load: u16, mit_run: bool) -> bool {
    if windows { mit_run || load != 0x2001 } else { macos && mit_run }
}

#[cfg(test)]
mod xemu_start_tests {
    use super::xemu_laedt_selbst as selbst;
    #[test]
    fn wer_laedt() {
        // (load, mit_run): mit Original-ROM, mit Open-ROMs und SYS-Zeile, andere Ladeadresse
        for (load, mit_run, win, mac) in [(0x2001, true, true, true), (0x2001, false, false, false), (0x4000, false, true, false)] {
            assert_eq!((selbst(true, false, load, mit_run), selbst(false, true, load, mit_run), selbst(false, false, load, mit_run)), (win, mac, false), "${load:04X} {mit_run}");
        }
    }
}

#[cfg(test)]
mod start_kind_tests {
    use super::*;

    /// Regressionstest zu Issue #24: jedes Zielsystem startet im zugehoerigen Emulator, nie stillschweigend in VICE x64sc
    #[test]
    fn jedes_ziel_startet_im_passenden_emulator() {
        let s = crate::settings::Settings::default();
        for (ziel, soll) in [("c64", "x64sc"), ("c128", "x128"), ("plus4", "xplus4"), ("c16", "xplus4"), ("vic20", "xvic"), ("pet", "xpet"), ("mega65", "xemu"), ("atari8", "atari800")] {
            assert_eq!(start_kind(&s, ziel, false), soll, "Ziel {ziel}");
        }
        assert_eq!(start_kind(&s, "atari8", true), "altirra");
    }
}

#[cfg(test)]
mod praefix_tests { use super::*; #[test] fn praefix_wird_entfernt() { assert_eq!(ohne_praefix(Path::new(r"\\?\C:\a\b.prg")), std::path::PathBuf::from(r"C:\a\b.prg")); assert_eq!(ohne_praefix(Path::new(r"\\?\UNC\s\f")), std::path::PathBuf::from(r"\\?\UNC\s\f")); assert_eq!(ohne_praefix(Path::new("/tmp/x")), std::path::PathBuf::from("/tmp/x")); } }

#[cfg(all(test, unix))]
mod early_exit_tests {
    use super::*;
    use std::time::Duration;
    fn sh(script: &str) -> Vec<String> { vec!["-c".into(), script.into()] }
    /// Die Tests teilen die Meldungsliste und das laufende Programm; deshalb nacheinander
    #[test]
    fn immediate_exit_reports_last_output_and_hint_others_stay_silent() {
        let _l = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        take_errors();
        spawn_watched_in("sh", &sh("echo \"Couldn't load kernal ROM\" >&2; echo zweite zeile; exit 1"), Duration::from_secs(3), Default::default()).unwrap();
        let v = wait_early_exit(Duration::from_secs(6));
        assert_eq!(v.len(), 1, "{v:?}");
        assert!(v[0].contains("sofort beendet") && v[0].contains("Rückgabewert 1") && v[0].contains("Einstellungen ▸ ROMs"), "{}", v[0]);
        assert!(v[0].contains("Couldn't load kernal ROM") && v[0].contains("zweite zeile"), "{}", v[0]);
        // Rückgabewert 0: kein Fehler
        spawn_watched_in("sh", &sh("echo fertig; exit 0"), Duration::from_secs(2), Default::default()).unwrap();
        assert!(wait_early_exit(Duration::from_millis(2500)).is_empty());
        // läuft weiter: nichts gemeldet; stop_running beendet ihn still
        spawn_watched_in("sh", &sh("sleep 30"), Duration::from_secs(1), Default::default()).unwrap();
        assert!(wait_early_exit(Duration::from_millis(1500)).is_empty());
        assert!(stop_running());
        // später Abbruch (nach dem Fenster): still
        spawn_watched_in("sh", &sh("sleep 1.5; exit 3"), Duration::from_millis(500), Default::default()).unwrap();
        assert!(wait_early_exit(Duration::from_millis(2500)).is_empty());
    }
}

/// Die Tests teilen das laufende Programm und die Meldungsliste und laufen deshalb nacheinander
#[cfg(test)]
static TEST_LOCK: Mutex<()> = Mutex::new(());

#[cfg(all(test, unix))]
mod ende_tests {
    use super::*;
    #[test] fn poll_exit_meldet_das_ende_eines_selbst_beendeten_prozesses_und_register_beendet_den_alten() {
        let _l = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        stop_running();
        adopt(std::process::Command::new("sh").args(["-c", "exit 3"]).spawn().unwrap());
        let t0 = std::time::Instant::now(); let mut r = None;
        while t0.elapsed().as_secs() < 5 { r = poll_exit(); if r.is_some() { break; } std::thread::sleep(std::time::Duration::from_millis(50)); }
        assert_eq!(r, Some(Some(3)), "Rückgabewert kommt an"); assert!(!is_running() && poll_exit().is_none(), "danach abgemeldet");
        // zweiter Start ersetzt den ersten: der erste wird beendet, nicht vergessen
        let a = std::process::Command::new("sleep").arg("30").spawn().unwrap(); let pid_a = a.id(); adopt(a);
        adopt(std::process::Command::new("sleep").arg("30").spawn().unwrap());
        std::thread::sleep(std::time::Duration::from_millis(200));
        let lebt = std::process::Command::new("kill").args(["-0", &pid_a.to_string()]).status().map(|s| s.success()).unwrap_or(false);
        assert!(!lebt, "der ersetzte Prozess läuft nicht mehr");
        assert!(is_running() && stop_running() && !is_running());
    }

    fn lebt(pid: i32) -> bool { let a = unsafe { libc::kill(pid, 0) } == 0; a && !zombie(pid) }
    fn pid_aus(c: &mut std::process::Child) -> i32 {
        // die Prozess-ID des innersten `sleep` aus der Ausgabe des Platzhalters lesen
        use std::io::BufRead; let mut l = String::new(); std::io::BufReader::new(c.stdout.take().unwrap()).read_line(&mut l).unwrap(); l.trim().parse().unwrap()
    }
    fn kette() -> std::process::Child {
        // wie VICE unter macOS: Wrapper → Wrapper → eigentlicher Prozess; der innerste meldet seine Nummer
        let mut cmd = std::process::Command::new("sh");
        cmd.args(["-c", "sh -c 'sh -c \"echo \\$\\$; sleep 30; true\"; true'; true"]).stdout(std::process::Stdio::piped()).stdin(std::process::Stdio::null());
        isolate(&mut cmd).spawn().unwrap()
    }

    #[test] fn beenden_trifft_die_ganze_wrapper_kette() {
        let _l = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        stop_running();
        let mut c = kette(); let innen = pid_aus(&mut c); adopt(c);
        assert!(lebt(innen) && is_running());
        assert!(stop_running());
        std::thread::sleep(std::time::Duration::from_millis(200));
        assert!(!lebt(innen), "der innerste Prozess ist beendet");
        assert!(!is_running());
    }

    #[test] fn ein_neuer_start_beendet_die_ganze_alte_kette() {
        let _l = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        stop_running();
        let mut a = kette(); let innen = pid_aus(&mut a); adopt(a);
        adopt(std::process::Command::new("sleep").arg("30").spawn().unwrap());
        std::thread::sleep(std::time::Duration::from_millis(200));
        assert!(!lebt(innen), "der alte innerste Prozess ist beendet");
        assert!(stop_running());
    }

    #[test] fn ohne_eigene_gruppe_wird_der_baum_ueber_die_eltern_kette_beendet() {
        let _l = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        stop_running();
        let mut cmd = std::process::Command::new("sh");
        cmd.args(["-c", "sh -c \"echo \\$\\$; sleep 30; true\"; true"]).stdout(std::process::Stdio::piped()).stdin(std::process::Stdio::null());
        let mut c = cmd.spawn().unwrap(); let innen = pid_aus(&mut c); adopt(c);
        assert!(stop_running());
        std::thread::sleep(std::time::Duration::from_millis(200));
        assert!(!lebt(innen));
    }

    #[test] fn ablage_faellt_mit_dem_ende_weg_ohne_dass_jemand_fragt() {
        let _l = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        stop_running();
        let d = std::env::temp_dir().join(format!("vc_ablage_ende_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("ablage")).unwrap();
        let img = d.join("ä.d64"); std::fs::write(&img, b"alt").unwrap();
        let ohne = |_: &Path| None;
        let u = vc_emu::asciipfad::Umgebung { kurz: &ohne, orte: vec![d.join("ablage")], verknuepfen: false };
        let (args, ablage) = vc_emu::asciipfad::umschreiben(&[img.to_str().unwrap().to_string()], &u);
        // der Platzhalter „speichert“ in die Kopie und endet
        spawn_watched_in("sh", &["-c".into(), "printf neu > \"$0\"".into(), args[0].clone()], std::time::Duration::ZERO, ablage).unwrap();
        let t0 = std::time::Instant::now();
        while std::fs::read(&img).unwrap() != b"neu" && t0.elapsed().as_secs() < 5 { std::thread::sleep(std::time::Duration::from_millis(50)); }
        assert_eq!(std::fs::read(&img).unwrap(), b"neu");
        assert_eq!(poll_exit(), Some(Some(0)), "das Ende bleibt abfragbar");
        assert_eq!(std::fs::read_dir(d.join("ablage")).unwrap().count(), 0);
        let _ = std::fs::remove_dir_all(d);
    }

    #[test] fn ende_wird_erst_gemeldet_wenn_auch_die_nachkommen_weg_sind() {
        let _l = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        stop_running();
        // der Wrapper endet sofort, der eigentliche Prozess läuft weiter
        let mut cmd = std::process::Command::new("sh");
        cmd.args(["-c", "sleep 1.5 & exit 0"]).stdin(std::process::Stdio::null());
        adopt(isolate(&mut cmd).spawn().unwrap());
        std::thread::sleep(std::time::Duration::from_millis(500));
        assert!(poll_exit().is_none() && is_running(), "läuft, solange ein Nachkomme lebt");
        let t0 = std::time::Instant::now(); let mut r = None;
        while t0.elapsed().as_secs() < 6 { r = poll_exit(); if r.is_some() { break; } std::thread::sleep(std::time::Duration::from_millis(100)); }
        assert_eq!(r, Some(Some(0)));
    }
}
