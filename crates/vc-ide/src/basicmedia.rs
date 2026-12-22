// SPDX-License-Identifier: GPL-3.0-or-later
//! Medien im nativen BASIC (`#include "graphics/hero.vcsprite"`, Konzept „Include von Medien“): die Haken für `vc_basic::include`.
//! Der Provider wandelt ein Medium des Projekts (Sprite, Zeichensatz, Song …) in DATA-Zeilen (Format `Data`) um; gewöhnliche Dateien liest der Kern selbst.
//! Der Hinweis auf Altpfade (`build/export/<name>.data.bas`) nennt das Medium, das stattdessen einzubinden ist.
use std::path::Path;
use std::sync::Arc;
use vc_basic::include::IncludeHooks;
use vc_basic::loader::{Content, Machine, Source};
use vc_media::include::{is_media_path, legacy_media, resolve_include, IncFormat};

/// Haken für Build und Umwandlung; `target`: Zielsystem (Profile anderer Systeme sind ein Fehler)
pub fn hooks(root: &Path, data: &Path, target: &str) -> IncludeHooks {
    let (r, d, t) = (root.to_path_buf(), data.to_path_buf(), target.to_string());
    let provider = Arc::new(move |p: &Path| -> Option<Result<String, String>> {
        if !is_media_path(&p.to_string_lossy()) { return None; }
        Some(resolve_include(&r, &d, p, IncFormat::Data, Some(&t)).map(|x| x.text).map_err(|e| e.to_string()))
    });
    let r2 = root.to_path_buf();
    let legacy = Arc::new(move |p: &Path| legacy_media(&r2, p));
    let (r3, d3, t3) = (root.to_path_buf(), data.to_path_buf(), target.to_string());
    let loader = Arc::new(move |p: &Path| loader_source(&r3, &d3, p, &t3));
    IncludeHooks { provider: Some(provider), legacy_hint: Some(legacy), loader: Some(loader) }
}

/// Bytes und Farben eines Mediums für den DATA-Loader (`#include … loader`); der Fehler ist der fertige Grund
pub fn loader_source(root: &Path, data: &Path, media: &Path, target: &str) -> Result<Source, String> {
    let abs = if media.is_absolute() { media.to_path_buf() } else {
        match std::path::absolute(media) { Ok(a) if a.is_file() => a, _ => root.join(media) }
    };
    let rel = vc_core::paths::rel_path(root, &abs);
    let text = std::fs::read_to_string(&abs).map_err(|_| vc_i18n::t!("media-include-medium-nicht-gefunden", p1 = &rel).to_string())?;
    source_from_text(root, data, &rel, &text, target)
}

/// Wie [`loader_source`] aus dem Inhalt der Mediendatei (Export-Dialog); `root`: Projektordner (Kachelsätze und Zeichensätze werden von dort gelesen)
pub fn source_from_text(root: &Path, data: &Path, rel: &str, text: &str, target: &str) -> Result<Source, String> {
    let fail = |e: String| vc_i18n::t!("media-include-medium-nicht-lesbar", p1 = rel, p2 = &e).to_string();
    let a = vc_media::parse_media(text).map_err(fail)?;
    let profiles = vc_media::load_profiles(data)?;
    let p = vc_media::profile(&profiles, &a.profile).map_err(fail)?;
    let id = vc_target::canonical_id(target);
    let mut systems = vec![id.to_string()];
    systems.extend(vc_media::project::compatible_systems(data, id));
    if !p.target.is_empty() && !systems.contains(&p.target) {
        return Err(vc_i18n::t!("media-include-profil-passt-nicht-zum-ziel", p1 = rel, p2 = &p.target, p3 = &systems.join(", ")).to_string());
    }
    // Farbe des Mediums, sonst Vorgabe des Profils
    let color = |key: &str| a.root["colors"][key].as_u64().or_else(|| p.raw["defaultColors"][key].as_u64()).unwrap_or(0).min(255) as u8;
    let unsupported = || vc_i18n::t!("media-loader-art-nicht-unterstuetzt").to_string();
    // System ohne Loader oder ohne diese Art: die Bytes braucht niemand, der Planer meldet den Grund (`B198`)
    let sys = vc_basic::loader::SystemData::load(data, id, None, None)?;
    let tiles = loader_kind(&a, p) == Some("tiles");
    let dummy = match p.kind.as_str() {
        _ if tiles => Some(Content::Tiles { bytes: vec![], multicolor: false, mc1: 0, mc2: 0, chars: vec![], attrs: vec![], border: 0, background: 0, fg: 0 }),
        "tileset" => Some(Content::Charset { bytes: vec![], multicolor: false, mc1: 0, mc2: 0, fg: 0, bg: 0 }),
        "sprite" => Some(Content::Sprite { frames: vec![], multicolor: false, color: 0, mc1: 0, mc2: 0 }),
        "charset" => Some(Content::Charset { bytes: vec![], multicolor: false, mc1: 0, mc2: 0, fg: 0, bg: 0 }),
        "screen" => Some(Content::Screen { chars: vec![], attrs: vec![], border: 0, background: 0, fg: 0 }),
        "pmg" => Some(Content::Pmg { players: vec![], colors: [0; 4], sizes: [0; 4], prior: 1 }),
        "palette" => Some(Content::Palette { rgb: vec![] }),
        "song" => Some(Content::Song { asm: vc_basic::loader::SongAsm::empty() }),
        "play" => Some(Content::Play { setup: vec![], play: vec![] }),
        _ => None,
    };
    let Some(dummy) = dummy else { return Err(unsupported()) };
    let offered = |s: &vc_basic::loader::SystemData, k: &str| s.kinds.iter().any(|x| x == k);
    let Some(sys) = sys.filter(|s| if tiles { offered(s, "charset") && offered(s, "screen") } else { offered(s, dummy.kind()) }) else { return Ok(Source { name: a.name, content: dummy }) };
    let content = match p.kind.as_str() {
        // Kachelsatz (nur der Zeichensatz) oder Screen-Bank (Zeichensatz und der erste Screen), Konzept Entscheidung 5
        "tileset" | "screen" if tiles || p.kind == "tileset" => {
            let c = vc_media::tiles::compose(root, &a.root, &profiles)?;
            let cp = vc_media::profile(&profiles, &c.profile)?;
            if cp.height != 8 || cp.bpp > 2 || cp.count != sys.charset_count { return Err(unsupported()); }
            if c.charset.len() > sys.charset_chars * 8 { return Err(vc_i18n::t!("media-loader-kacheln-zeichensatz-zu-gross", p1 = rel, p2 = c.charset.len() / 8, p3 = sys.charset_chars).to_string()); }
            let cc = |k: &str| c.charset_colors[k].as_u64().or_else(|| cp.raw["defaultColors"][k].as_u64()).unwrap_or(0).min(255) as u8;
            let Some(sc) = c.screens.first() else {
                return Ok(Source { name: a.name, content: Content::Charset { bytes: c.charset, multicolor: c.multicolor, mc1: cc("mc1"), mc2: cc("mc2"), fg: cc("fg"), bg: cc("bg") } });
            };
            if sc.w != sys.screen_size.0 || sc.h > sys.screen_size.1 {
                return Err(vc_i18n::t!("media-loader-kacheln-screen-passt-nicht", p1 = rel, p2 = &sc.name, p3 = sc.w, p4 = sc.h, p5 = sys.screen_size.0, p6 = sys.screen_size.1).to_string());
            }
            let sp = |k: &str| sc.palette[k].as_u64().or_else(|| p.raw["defaultColors"][k].as_u64()).unwrap_or(0).min(255) as u8;
            Content::Tiles { bytes: c.charset, multicolor: c.multicolor, mc1: cc("mc1"), mc2: cc("mc2"), chars: sc.chars.clone(), attrs: sc.colors.clone(), border: sp("border"), background: sp("bg"), fg: sp("fg") }
        }
        "sprite" if p.width * p.bpp == 24 && p.height == 21 => {
            let frames = vc_media::encode(&a, p)?;
            if frames.is_empty() { return Err(unsupported()); }
            let first = &a.root["frames"][0];
            Content::Sprite { frames, multicolor: vc_media::sprite::frame_is_mc(p, first), color: color("sprite"), mc1: color("mc1"), mc2: color("mc2") }
        }
        "charset" if p.height == 8 && p.bpp <= 2 && p.count == sys.charset_count => Content::Charset { bytes: vc_media::encode(&a, p)?, multicolor: p.bpp == 2, mc1: color("mc1"), mc2: color("mc2"), fg: color("fg"), bg: color("bg") },
        "screen" if p.width == sys.screen_size.0 && p.height <= sys.screen_size.1 && !vc_media::tiles::is_bank(&a.root) => {
            let (chars, attrs) = vc_media::encode_screen(&a, p)?;
            if !attrs.is_empty() && attrs.len() != chars.len() { return Err(unsupported()); }
            Content::Screen { chars, attrs, border: color("border"), background: color("bg"), fg: color("fg") }
        }
        "pmg" => {
            let bytes = vc_media::encode(&a, p)?;
            let rows = a.root["height"].as_u64().unwrap_or(p.height as u64) as usize;
            if p.block == 0 || rows == 0 || rows > p.block || bytes.is_empty() { return Err(unsupported()); }
            let players = bytes.chunks(p.block).take(4).map(|c| c[..rows.min(c.len())].to_vec()).collect();
            let (mut colors, mut sizes) = ([0u8; 4], [0u8; 4]);
            for i in 0..4 {
                colors[i] = color(&format!("P{i}"));
                sizes[i] = a.root["hw"]["sizep"][i].as_u64().filter(|v| [0, 1, 3].contains(v)).unwrap_or(0) as u8;
            }
            Content::Pmg { players, colors, sizes, prior: a.root["hw"]["prior"].as_u64().filter(|v| [1, 2, 4, 8].contains(v)).unwrap_or(1) as u8 }
        }
        "palette" => Content::Palette { rgb: vc_media::encode_palette(&a)?.into_iter().flat_map(|(_, b)| b).collect() },
        // C64-Tracker-Lied: Spielroutine und Tabellen, übersetzt wird beim Planen für den gewählten Platz
        "song" => {
            let (chip, ch) = (p.raw["chip"].as_str().unwrap_or(""), p.raw["channels"].as_u64().unwrap_or(0) as usize);
            if let Some(why) = crate::listen::unsupported_reason(&p.id, chip, ch) { return Err(why); }
            let tables = crate::listen::song_tables(data, text)?;
            let dir = data.join("templates/player");
            let source = format!("{SONG_HEAD}{tables}");
            let cpu = vc_target::load_cpu(data, "6510")?;
            let key = source.clone();
            let assemble = move |org: usize| -> Result<Vec<u8>, String> {
                let src = source.replace("{ORG}", &format!("${org:04X}"));
                let mut o = vc_asm::Options::new("song.asm", vc_asm::Policy::Warn);
                o.include_dirs.push(dir.clone());
                let out = vc_asm::assemble(&src, &cpu, &o).map_err(|d| d.iter().find(|x| x.is_error()).map(|x| x.to_string()).unwrap_or_else(|| "Assemblerfehler".into()))?;
                let prg = vc_asm::to_prg(&out).map_err(|m| m.to_string())?;
                if prg.len() < 3 || u16::from_le_bytes([prg[0], prg[1]]) as usize != org { return Err(format!("Ladeadresse {org:04X} erwartet")); }
                Ok(prg[2..].to_vec())
            };
            let size = assemble(0xC000).map_err(|e| vc_i18n::t!("media-loader-lied-nicht-uebersetzbar", p1 = rel, p2 = &e).to_string())?.len();
            let asm = vc_basic::loader::SongAsm { assemble: std::sync::Arc::new(assemble), size, key };
            Content::Song { asm }
        }
        // BASIC-65-Lied: die Zeilen von `PLAY` ohne Nummern (Einstellungen beim Laden, Töne beim Aktivieren)
        "play" => {
            let basic = vc_media::play::to_basic(&a.root, &a.name)?;
            let (mut setup, mut play) = (vec![], vec![]);
            for l in basic.lines() {
                let t = l.split_once(' ').map_or("", |x| x.1);
                if t.starts_with("REM") || t.is_empty() { continue; }
                if t.starts_with("PLAY") { play.push(t.to_string()); } else { setup.push(t.to_string()); }
            }
            if play.is_empty() { return Err(unsupported()); }
            Content::Play { setup, play }
        }
        _ => return Err(unsupported()),
    };
    Ok(Source { name: a.name, content })
}

/// Art, unter der der Loader das Medium führt: eine Screen-Bank ist `tiles` (Zeichensatz und Bildschirm), ein Kachelsatz `charset`
pub fn loader_kind<'a>(a: &'a vc_media::Media, p: &vc_media::Profile) -> Option<&'a str> {
    if p.kind == "screen" && vc_media::tiles::is_bank(&a.root) { Some("tiles") } else if p.kind == "tileset" { Some("charset") } else { Some(a.kind.as_str()) }
}

/// Kopf des Programms, das ein Tracker-Lied spielt: Einsprung `ORG` startet das Lied (Rasterinterrupt, ein Takt je Bild), danach läuft BASIC
/// weiter. Der Interrupt springt in den KERNAL ($EA31), damit Tastatur und Uhr weiterlaufen.
const SONG_HEAD: &str = "\
.target c64
.cpu 6510 { illegals = deny }
.org {ORG}
.include \"music.inc\"
init:   sei
        music_init song_order, song_patterns, song_ins, song_speed, song_rows, song_patsize
        lda #$7f
        sta $dc0d
        sta $dd0d
        lda $dc0d
        lda $dd0d
        lda #$01
        sta $d01a
        lda #$00
        sta $d012
        lda $d011
        and #$7f
        sta $d011
        lda #<irq
        sta $0314
        lda #>irq
        sta $0315
        cli
        rts
irq:    lda #$01
        sta $d019
        jsr music_play
        jmp $ea31
music_runtime
";

/// Zahlen des Loaders zum Ziel (Speicherausbau und Dialekt eingerechnet), `None`: noch keine geprüften Zahlen
pub fn loader_data(data: &Path, tgt: &vc_target::Target, dialect: &str) -> Result<Option<vc_basic::loader::SystemData>, String> {
    vc_basic::loader::SystemData::load(data, &tgt.id, tgt.memory_config().map(|m| m.id.as_str()), Some(dialect))
}

/// Speicherlage, die der Loader-Planer zum Zielsystem braucht (VC-20 ab 8 KB: BASIC beginnt bei $1201)
pub fn loader_machine<'a>(system: &'a str, dialect: &'a str, tgt: &vc_target::Target) -> Machine<'a> {
    Machine { system, dialect, vic20_expanded: system == "vic20" && tgt.basic_load_addr == Some(0x1201) }
}
