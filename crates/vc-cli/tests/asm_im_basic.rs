// SPDX-License-Identifier: GPL-3.0-or-later
//! `#asm` im nativen BASIC über alle Zielsysteme: Build mit `vcc basic`, Ablage des Codes, Ersetzen von `asm.<Label>`, mehrere `#asm`-Zeilen,
//! `#asm` in eingebundenen Dateien. Dazu zwei Lauftests gegen echte Emulatoren (nur mit `VC_EMU_TESTS=1`): C64 in VICE, MEGA65 in Xemu.
use std::path::PathBuf;
use std::process::{Command, Output};

/// VICE-Tests laufen nacheinander (gleicher Port des Monitors)
static VICE_SPERRE: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn vcc() -> Command { let mut c = Command::new(env!("CARGO_BIN_EXE_vcc"));
    c.env("VC_TEST_ISOLATION", "1"); c.env("VC_LANG", "de").env("VC_DATA", PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data")); c }
fn tmp(name: &str) -> PathBuf { let d = std::env::temp_dir().join(format!("vc-asmb-{name}-{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(&d).unwrap(); d }
/// Code, der $C100 beschreibt (auf allen Systemen RAM, beim MEGA65 siehe Lauftest) und zurückkehrt: `lda #123 / sta $c100 / rts` = 6 Byte.
const CODE: &str = ".org asm_base\nstart: lda #123\n       sta $c100\n       rts\n";
const CODE_BYTES: [u8; 6] = [0xA9, 123, 0x8D, 0x00, 0xC1, 0x60];

fn bau(d: &std::path::Path, bas: &str, system: &str) -> (Output, PathBuf) {
    let out = d.join(format!("{}-{system}.prg", bas.trim_end_matches(".bas")));
    let o = vcc().current_dir(d).args(["basic", bas, "--target", system, "-o", out.to_str().unwrap()]).output().unwrap();
    (o, out)
}
/// Adresse aus „Maschinencode: datei bei $XXXX, n Bytes“
fn adresse(stdout: &str, datei: &str) -> u32 {
    let z = stdout.lines().find(|l| l.contains(&format!("Maschinencode: {datei} bei $"))).unwrap_or_else(|| panic!("keine Zeile für {datei}: {stdout}"));
    let hex: String = z.split('$').nth(1).unwrap().chars().take_while(|c| c.is_ascii_hexdigit()).collect();
    u32::from_str_radix(&hex, 16).unwrap()
}
fn enthaelt(hay: &[u8], nadel: &[u8]) -> bool { hay.windows(nadel.len()).any(|w| w == nadel) }

#[test]
fn commodore_legt_den_code_hinter_den_text_und_setzt_die_adresse_ein() {
    let d = tmp("cbm");
    std::fs::write(d.join("code.asm"), CODE).unwrap();
    std::fs::write(d.join("t.bas"), "#asm \"code.asm\"\nSYS asm.start\n").unwrap();
    for sys in ["c64", "c128", "plus4", "vic20", "c16"] {
        let (o, prg) = bau(&d, "t.bas", sys);
        assert!(o.status.success(), "{sys}: {}", String::from_utf8_lossy(&o.stderr));
        let a = adresse(&String::from_utf8_lossy(&o.stdout), "code.asm");
        let b = std::fs::read(&prg).unwrap();
        assert_eq!(&b[b.len() - 6..], &CODE_BYTES, "{sys}: Code nicht am Ende");
        assert!(enthaelt(&b, a.to_string().as_bytes()), "{sys}: Dezimaladresse {a} fehlt im Programm");
        // die Ladeadresse des Programms plus seine Länge ergibt die Adresse des Codes (Code steht unmittelbar hinter dem BASIC-Text)
        let laden = u32::from(b[0]) | u32::from(b[1]) << 8;
        assert_eq!(laden + b.len() as u32 - 2 - 6, a, "{sys}: Code liegt nicht hinter dem Text");
    }
}

#[test]
fn mega65_legt_den_code_als_data_zeilen_ab() {
    let d = tmp("m65");
    std::fs::write(d.join("code.asm"), CODE).unwrap();
    std::fs::write(d.join("t.bas"), "#asm \"code.asm\"\nSYS asm.start\n").unwrap();
    let (o, prg) = bau(&d, "t.bas", "mega65");
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let so = String::from_utf8_lossy(&o.stdout);
    let a = adresse(&so, "code.asm");
    assert!(so.contains("@asm_data = Zeile"), "{so}");
    let b = std::fs::read(&prg).unwrap();
    assert!(enthaelt(&b, format!("{a},6").as_bytes()), "Kopf `adresse,anzahl` fehlt");
    assert!(enthaelt(&b, b"169,123,141,0,193,96"), "DATA-Werte fehlen");
    assert!(enthaelt(&b, a.to_string().as_bytes()));
}

#[test]
fn mehrere_asm_zeilen_werden_nacheinander_abgelegt_und_alle_labels_aufgeloest() {
    let d = tmp("mehr");
    std::fs::write(d.join("a.asm"), CODE).unwrap();
    std::fs::write(d.join("b.asm"), ".org asm_base\nbeta: lda #5\n      rts\n").unwrap();
    std::fs::write(d.join("m.bas"), "#asm \"a.asm\"\n#asm \"b.asm\"\nSYS asm.start:SYS asm.beta\n").unwrap();
    let (o, prg) = bau(&d, "m.bas", "c64");
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let so = String::from_utf8_lossy(&o.stdout);
    let (a, b2) = (adresse(&so, "a.asm"), adresse(&so, "b.asm"));
    assert_eq!(b2, a + 6, "b.asm liegt nicht unmittelbar hinter a.asm");
    let b = std::fs::read(&prg).unwrap();
    assert_eq!(&b[b.len() - 9..], &[0xA9, 123, 0x8D, 0x00, 0xC1, 0x60, 0xA9, 5, 0x60]);
    assert!(enthaelt(&b, a.to_string().as_bytes()) && enthaelt(&b, b2.to_string().as_bytes()));
}

#[test]
fn asm_in_einer_eingebundenen_datei_gilt_fuer_das_ganze_programm() {
    let d = tmp("inc");
    std::fs::write(d.join("code.asm"), CODE).unwrap();
    std::fs::write(d.join("lib.bas"), "#asm \"code.asm\"\n").unwrap();
    std::fs::write(d.join("main.bas"), "#include \"lib.bas\"\nSYS asm.start\n").unwrap();
    let (o, prg) = bau(&d, "main.bas", "c64");
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let b = std::fs::read(&prg).unwrap();
    assert_eq!(&b[b.len() - 6..], &CODE_BYTES);
    assert!(enthaelt(&b, adresse(&String::from_utf8_lossy(&o.stdout), "code.asm").to_string().as_bytes()));
}

#[test]
fn fehler_b177_bei_unbekanntem_label_und_b114_bei_fehlender_datei() {
    let d = tmp("fehler");
    std::fs::write(d.join("code.asm"), CODE).unwrap();
    std::fs::write(d.join("f.bas"), "#asm \"code.asm\"\nSYS asm.fehlt\n").unwrap();
    let (o, _) = bau(&d, "f.bas", "c64");
    assert!(!o.status.success() && String::from_utf8_lossy(&o.stderr).contains("B177"), "{}", String::from_utf8_lossy(&o.stderr));
    std::fs::write(d.join("g.bas"), "#asm \"gibtsnicht.asm\"\nSYS asm.start\n").unwrap();
    let (o, _) = bau(&d, "g.bas", "c64");
    assert!(!o.status.success() && String::from_utf8_lossy(&o.stderr).contains("B114"), "{}", String::from_utf8_lossy(&o.stderr));
}

/// C64 in VICE: das Programm startet von selbst (BASIC-Start), `SYS asm.start` schreibt 123 nach $C100.
#[test]
fn c64_lauf_in_vice_der_code_laeuft_und_kehrt_zurueck() {
    if std::env::var("VC_EMU_TESTS").is_err() { eprintln!("übersprungen (VC_EMU_TESTS=1 setzen)"); return; }
    use vc_emu::{Backend, Vice};
    let _sperre = VICE_SPERRE.lock().unwrap_or_else(|e| e.into_inner());
    let d = tmp("vice");
    std::fs::write(d.join("code.asm"), CODE).unwrap();
    // Der Code schreibt nach dem Aufruf; das BASIC setzt danach $C101 auf 77 (Rückkehr belegt)
    std::fs::write(d.join("t.bas"), "#asm \"code.asm\" as sp\nGOSUB @asm_sp\nSYS asm.sp.start\nPOKE 49409,77\nEND\n").unwrap();
    let (o, prg) = bau(&d, "t.bas", "c64");
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let mut v = Vice::launch(prg.to_str().unwrap(), None).expect("VICE starten");
    v.cont().unwrap();
    let mut w = (0u8, 0u8);
    for _ in 0..40 { std::thread::sleep(std::time::Duration::from_millis(500)); v.pause().unwrap(); let m = v.read_mem(0xC100, 2).unwrap(); w = (m[0], m[1]); if w == (123, 77) { break; } v.cont().unwrap(); }
    v.stop();
    assert_eq!(w, (123, 77), "Code lief nicht oder kehrte nicht zurück ($C100/$C101)");
}

/// MEGA65 in Xemu: der vom Build erzeugte Loader `@asm_sp` liest die DATA-Zeilen in den Speicher, danach läuft der Code.
/// Nicht auf macOS: Xemu stürzt dort beim Fortsetzen nach dem Anhalten ab, und auch der Test `xemu_runs_a_basic_program` in `vc-emu` läuft dort nicht.
/// Ungeprüft auf Windows und Linux (nicht auf diesem Rechner gelaufen).
#[test]
fn mega65_lauf_in_xemu_lader_aus_data_zeilen_und_aufruf() {
    if std::env::var("VC_EMU_TESTS").is_err() || cfg!(target_os = "macos") { eprintln!("übersprungen (VC_EMU_TESTS=1 setzen; nicht auf macOS)"); return; }
    use vc_emu::{Backend, Mega65};
    let sd = Mega65::xemu_sd_dir().expect("MEGA65.ROM nicht gefunden (VC_XEMU_SD setzen)");
    let d = tmp("xemu");
    std::fs::write(d.join("code.asm"), CODE).unwrap();
    // benanntes Programm: der Build erzeugt den Loader `@asm_sp` (BANK 0, DATA lesen, POKE); das Programm ruft ihn nur auf
    std::fs::write(d.join("t.bas"), "#asm \"code.asm\" as sp\nPOKE 6402,1\nGOSUB @asm_sp\nPOKE 6403,1\nSYS asm.sp.start\nPOKE 6401,77\nEND\n").unwrap();
    let (o, prg) = bau(&d, "t.bas", "mega65");
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    // Xemu lädt das Programm selbst (`-prg`) und startet es mit RUN; Anhalten und Fortsetzen über den Monitor ist auf dem Mac nicht möglich (Xemu stürzt ab)
    let mut m = Mega65::launch_xemu_with(None, &sd, &["-prg".to_string(), prg.to_str().unwrap().to_string(), "-prgmode".to_string(), "65".to_string()]).expect("Xemu starten");
    let mut w = (0u8, 0u8);
    for _ in 0..40 { std::thread::sleep(std::time::Duration::from_millis(500)); let x = m.read_mem(0x1901, 1).unwrap(); let y = m.read_mem(0xC100, 1).unwrap(); w = (y[0], x[0]); if w == (123, 77) { break; } }
    let marken = m.read_mem(0x1902, 2).unwrap();
    m.stop();
    assert_eq!(w, (123, 77), "Lader/Code lief nicht ($C100/$1901; Marken Start/Lader fertig: {marken:?})");
}

#[test]
fn benannte_programme_eigener_namensraum_und_loader_auf_allen_systemen() {
    let d = tmp("benannt");
    std::fs::write(d.join("a.asm"), CODE).unwrap();
    std::fs::write(d.join("b.asm"), ".org asm_base\nstart: lda #5\n       rts\nlinks: lda #6\n       rts\n").unwrap();
    std::fs::write(d.join("n.bas"), "#asm \"a.asm\" as eins\n#asm \"b.asm\" as zwei\nGOSUB @asm_eins\nGOSUB @asm_zwei\nSYS asm.eins.start\nSYS asm.zwei.links\nPRINT asm.zwei.base_addr\n").unwrap();
    for sys in ["c64", "c128", "plus4", "vic20", "c16", "mega65"] {
        let (o, prg) = bau(&d, "n.bas", sys);
        assert!(o.status.success(), "{sys}: {}", String::from_utf8_lossy(&o.stderr));
        let so = String::from_utf8_lossy(&o.stdout);
        let (a, b2) = (adresse(&so, "a.asm"), adresse(&so, "b.asm"));
        assert_eq!(b2, a + 6, "{sys}: zwei.asm liegt nicht hinter eins.asm");
        assert!(so.contains("@asm_eins = Zeile") && so.contains("@asm_zwei = Zeile"), "{sys}: Loader-Labels fehlen: {so}");
        let b = std::fs::read(&prg).unwrap();
        // eins.start = a, zwei.links = b2 + 3 (hinter `lda #5 / rts`), zwei.base_addr = b2
        for z in [a, b2 + 3, b2] { assert!(enthaelt(&b, z.to_string().as_bytes()), "{sys}: Adresse {z} fehlt"); }
        if sys == "mega65" { assert!(enthaelt(&b, format!("{a},6").as_bytes()) && enthaelt(&b, format!("{b2},6").as_bytes()), "mega65: DATA-Köpfe fehlen"); }
    }
    // doppelter Name und ungültiger Name
    std::fs::write(d.join("d.bas"), "#asm \"a.asm\" as x\n#asm \"b.asm\" as x\n").unwrap();
    let (o, _) = bau(&d, "d.bas", "c64");
    assert!(!o.status.success() && String::from_utf8_lossy(&o.stderr).contains("B177"), "{}", String::from_utf8_lossy(&o.stderr));
}

/// Mit festem `.org` nennen Build-Protokoll und `asm.…base_addr` die echte Adresse, nicht den Standardplatz; der nächste Block bleibt auf dem Standardplatz.
#[test]
fn feste_adresse_gilt_auch_fuer_base_addr() {
    let d = tmp("fest");
    std::fs::write(d.join("a.asm"), ".org $8000\nstart: rts\n").unwrap();
    std::fs::write(d.join("b.asm"), ".org asm_base\nstart: rts\n").unwrap();
    std::fs::write(d.join("n.bas"), "#asm \"a.asm\" as fest\n#asm \"b.asm\" as frei\nPRINT asm.fest.base_addr\nPRINT asm.frei.base_addr\n").unwrap();
    let (o, prg) = bau(&d, "n.bas", "mega65");
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let so = String::from_utf8_lossy(&o.stdout);
    assert_eq!((adresse(&so, "a.asm"), adresse(&so, "b.asm")), (0x8000, 0x1800), "{so}");
    let b = std::fs::read(&prg).unwrap();
    assert!(enthaelt(&b, b"32768") && enthaelt(&b, b"6144"), "base_addr falsch");
    // ohne Namen ebenso
    std::fs::write(d.join("u.bas"), "#asm \"a.asm\"\nPRINT asm.base_addr\n").unwrap();
    let (o, prg) = bau(&d, "u.bas", "mega65");
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    assert!(enthaelt(&std::fs::read(&prg).unwrap(), b"32768"), "base_addr ohne Namen falsch");
}

/// Das mitgelieferte Beispiel `c64/asm_im_basic` läuft in VICE: Rahmen- und Hintergrundfarbe ($D020/$D021) wechseln.
#[test]
fn beispiel_c64_asm_im_basic_wechselt_die_farben_in_vice() {
    if std::env::var("VC_EMU_TESTS").is_err() { eprintln!("übersprungen (VC_EMU_TESTS=1 setzen)"); return; }
    use vc_emu::{Backend, Vice};
    let _sperre = VICE_SPERRE.lock().unwrap_or_else(|e| e.into_inner());
    let ex = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/c64/asm_im_basic");
    let d = tmp("beispiel");
    let (o, prg) = { let out = d.join("b.prg");
        let o = vcc().current_dir(&ex).args(["basic", "asm_im_basic.bas", "--target", "c64", "-o", out.to_str().unwrap()]).output().unwrap(); (o, out) };
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let mut v = Vice::launch(prg.to_str().unwrap(), None).expect("VICE starten");
    v.cont().unwrap();
    let (mut rand, mut grund) = (std::collections::BTreeSet::new(), std::collections::BTreeSet::new());
    for _ in 0..30 { std::thread::sleep(std::time::Duration::from_millis(400)); v.pause().unwrap(); let m = v.read_mem(0xD020, 2).unwrap(); rand.insert(m[0] & 15); grund.insert(m[1] & 15); v.cont().unwrap(); }
    v.stop();
    assert!(rand.len() >= 4 && grund.len() >= 4, "Farben wechseln nicht: Rahmen {rand:?}, Hintergrund {grund:?}");
}

/// C64 mit `data`: der Code kommt als DATA-Zeilen, der Loader senkt die BASIC-Obergrenze ab und lädt ihn; die Farben wechseln wie ohne `data`.
#[test]
fn c64_data_laedt_den_code_aus_data_zeilen_und_senkt_die_obergrenze_in_vice() {
    if std::env::var("VC_EMU_TESTS").is_err() { eprintln!("übersprungen (VC_EMU_TESTS=1 setzen)"); return; }
    use vc_emu::{Backend, Vice};
    let _sperre = VICE_SPERRE.lock().unwrap_or_else(|e| e.into_inner());
    let ex = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/c64/asm_im_basic");
    let d = tmp("c64data");
    for f in ["rahmen.asm", "grund.asm"] { std::fs::copy(ex.join(f), d.join(f)).unwrap(); }
    let bas = std::fs::read_to_string(ex.join("asm_im_basic.bas")).unwrap().replace("as rahmen\n", "as rahmen data\n").replace("as grund\n", "as grund data\n");
    assert!(bas.contains("as rahmen data"));
    std::fs::write(d.join("a.bas"), bas).unwrap();
    let prg = d.join("a.prg");
    let o = vcc().current_dir(&d).args(["basic", "a.bas", "--target", "c64", "-o", prg.to_str().unwrap()]).output().unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let mut v = Vice::launch(prg.to_str().unwrap(), None).expect("VICE starten");
    v.cont().unwrap();
    let (mut rand, mut grund) = (std::collections::BTreeSet::new(), std::collections::BTreeSet::new());
    let mut zeiger = (0u8, 0u8);
    for _ in 0..30 { std::thread::sleep(std::time::Duration::from_millis(400)); v.pause().unwrap(); let m = v.read_mem(0xD020, 2).unwrap(); rand.insert(m[0] & 15); grund.insert(m[1] & 15); let z = v.read_mem(0x33, 6).unwrap(); zeiger = (z[0 + 4], z[1 + 4]); let fre = z[1]; assert_eq!(fre, zeiger.1, "FRETOP und MEMSIZ gleich hoch"); v.cont().unwrap(); }
    v.stop();
    assert!(zeiger.1 < 0xA0, "Obergrenze nicht abgesenkt: MEMSIZ-Seite {:02X}", zeiger.1);
    assert!(rand.len() >= 4 && grund.len() >= 4, "Farben wechseln nicht: Rahmen {rand:?}, Hintergrund {grund:?}");
}

/// Konfliktprüfung bei DATA-Zeilen: ein festes `.org` ist erlaubt, wenn es im freien RAM des Systems liegt; sonst Fehler mit Adresse und erlaubten Bereichen.
#[test]
fn festes_org_wird_gegen_den_erlaubten_speicher_geprueft() {
    let d = tmp("org");
    let code = |org: &str| format!(".org {org}\nstart: lda #1\n       rts\n");
    // (System, Zusatz, .org, ok?)
    let faelle = [("mega65", "", "$1900", true), ("mega65", "", "$8000", true), ("mega65", "", "$C800", false), ("mega65", "", "$D000", false), ("mega65", "", "$2000", false),
                  ("c64", " data", "$C000", true), ("c64", " data", "$8000", true), ("c64", " data", "$D000", false), ("c64", " data", "$0400", false), ("c64", " data", "$A000", false),
                  ("atari8", "", "$0600", true), ("atari8", "", "$5000", true), ("atari8", "", "$D000", false), ("atari8", "", "$2000", false)];
    for (sys, zusatz, org, ok) in faelle {
        std::fs::write(d.join("code.asm"), code(org)).unwrap();
        let aufruf = if sys == "atari8" { "X = USR(asm.start)" } else { "SYS asm.start" };
        std::fs::write(d.join("t.bas"), format!("#asm \"code.asm\"{zusatz}\n{aufruf}\n")).unwrap();
        let (o, _) = bau(&d, "t.bas", sys);
        let err = String::from_utf8_lossy(&o.stderr).to_string() + &String::from_utf8_lossy(&o.stdout);
        if ok { assert!(o.status.success(), "{sys} {org} sollte bauen: {err}"); }
        else { assert!(!o.status.success(), "{sys} {org} sollte scheitern"); assert!(err.contains("erlaubt"), "{sys} {org}: {err}"); }
    }
}

/// `data` hinter `#asm` auf Systemen ohne Unterstützung (noch nicht C128, Plus/4, C16, VC-20): klare Meldung statt stillem Verhalten
#[test]
fn data_auf_nicht_unterstuetzten_commodore_systemen_ist_ein_fehler() {
    let d = tmp("datanein");
    std::fs::write(d.join("code.asm"), CODE).unwrap();
    std::fs::write(d.join("t.bas"), "#asm \"code.asm\" data\nSYS asm.start\n").unwrap();
    for sys in ["c128", "plus4", "vic20", "c16"] {
        let (o, _) = bau(&d, "t.bas", sys);
        assert!(!o.status.success(), "{sys}");
        assert!(String::from_utf8_lossy(&o.stderr).contains("noch nicht unterstützt") || String::from_utf8_lossy(&o.stdout).contains("noch nicht unterstützt"), "{sys}");
    }
    // C64, MEGA65 und Atari akzeptieren `data`
    for sys in ["c64", "mega65", "atari8"] { if sys == "atari8" { std::fs::write(d.join("t.bas"), "#asm \"code.asm\" data\nX = USR(asm.start)\n").unwrap(); } let (o, _) = bau(&d, "t.bas", sys); assert!(o.status.success(), "{sys}: {}", String::from_utf8_lossy(&o.stderr)); }
}

/// Block `#asm name` … `#endasm` direkt im BASIC-Text: derselbe Build wie mit der Datei-Form (byte-gleich), auf C64 (hinter dem Text und mit `data`), MEGA65 und Atari.
#[test]
fn block_im_text_baut_wie_die_datei_form() {
    let d = tmp("block");
    let code = "        lda #123\nstart:  sta $c100\n        rts\n";
    std::fs::write(d.join("code.asm"), format!(".org asm_base\n{code}")).unwrap();
    for (sys, zusatz, aufruf) in [("c64", "", "SYS asm.eins.start"), ("c64", " data", "SYS asm.eins.start"), ("mega65", "", "SYS asm.eins.start"), ("atari8", "", "X = USR(asm.eins.start)")] {
        let (kopf, rest) = (format!("#asm \"code.asm\" as eins{zusatz}"), format!("GOSUB @asm_eins\n{aufruf}\n"));
        std::fs::write(d.join("datei.bas"), format!("{kopf}\n{rest}")).unwrap();
        std::fs::write(d.join("block.bas"), format!("#asm eins{zusatz}\n{code}#endasm\n{rest}")).unwrap();
        let (o1, p1) = bau(&d, "datei.bas", sys);
        let (o2, p2) = bau(&d, "block.bas", sys);
        assert!(o1.status.success(), "{sys}{zusatz} Datei: {}", String::from_utf8_lossy(&o1.stderr));
        assert!(o2.status.success(), "{sys}{zusatz} Block: {}{}", String::from_utf8_lossy(&o2.stderr), String::from_utf8_lossy(&o2.stdout));
        assert_eq!(std::fs::read(p1).unwrap(), std::fs::read(p2).unwrap(), "{sys}{zusatz}: Block und Datei-Form müssen gleich bauen");
    }
}

/// Fehler im Block zeigen auf die Zeile im BASIC-Text; fehlendes `#endasm` und ungültiger Name sind B177
#[test]
fn block_fehler_zeigen_auf_die_zeile_im_basic_text() {
    let d = tmp("blockfehler");
    std::fs::write(d.join("a.bas"), "PRINT 1\n#asm eins\n        lda #1\n        bogus #2\n        rts\n#endasm\nSYS asm.eins.x\n").unwrap();
    let (o, _) = bau(&d, "a.bas", "c64");
    let t = String::from_utf8_lossy(&o.stderr).to_string() + &String::from_utf8_lossy(&o.stdout);
    assert!(!o.status.success(), "{t}");
    assert!(t.contains("a.bas:4") || t.contains(":4:"), "Zeile 4 erwartet: {t}");
    std::fs::write(d.join("b.bas"), "#asm eins\n  rts\nPRINT 1\n").unwrap();
    let (o, _) = bau(&d, "b.bas", "c64");
    assert!(!o.status.success()); assert!(String::from_utf8_lossy(&o.stderr).contains("B177") || String::from_utf8_lossy(&o.stdout).contains("B177"));
    std::fs::write(d.join("c.bas"), "#asm 1x\n  rts\n#endasm\n").unwrap();
    let (o, _) = bau(&d, "c.bas", "c64");
    assert!(!o.status.success());
}

/// Umwandlungen (`--to-labels`, `--to-numbers`) lassen den Assembler im Block unangetastet
#[test]
fn umwandlungen_lassen_den_block_unberuehrt() {
    let d = tmp("blockconv");
    let src = "10 GOSUB 100\n20 END\n#asm eins\n        lda #1\nstart:  jmp start   ; 10 20\n        rts\n#endasm\n100 PRINT 1: RETURN\n";
    let f = d.join("w.bas");
    std::fs::write(&f, src).unwrap();
    let o = vcc().args(["basic", "--to-labels", f.to_str().unwrap(), "--write"]).output().unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let neu = std::fs::read_to_string(&f).unwrap();
    for z in ["        lda #1", "start:  jmp start   ; 10 20", "        rts", "#endasm"] { assert!(neu.lines().any(|l| l == z), "{z:?} in:\n{neu}"); }
    let o = vcc().args(["basic", "--to-numbers", f.to_str().unwrap(), "--write"]).output().unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let neu = std::fs::read_to_string(&f).unwrap();
    for z in ["        lda #1", "start:  jmp start   ; 10 20", "        rts"] { assert!(neu.lines().any(|l| l == z), "{z:?} in:\n{neu}"); }
}

/// Das mitgelieferte Beispiel `c64/asm_block` (Assembler im Text, `data`) läuft in VICE: Farben wechseln, die BASIC-Obergrenze ist abgesenkt.
#[test]
fn beispiel_c64_asm_block_laeuft_in_vice() {
    if std::env::var("VC_EMU_TESTS").is_err() { eprintln!("übersprungen (VC_EMU_TESTS=1 setzen)"); return; }
    use vc_emu::{Backend, Vice};
    let _sperre = VICE_SPERRE.lock().unwrap_or_else(|e| e.into_inner());
    let ex = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/c64/asm_block");
    let d = tmp("beispielblock");
    let prg = d.join("b.prg");
    let o = vcc().current_dir(&ex).args(["basic", "asm_block.bas", "--target", "c64", "-o", prg.to_str().unwrap()]).output().unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let mut v = Vice::launch(prg.to_str().unwrap(), None).expect("VICE starten");
    v.cont().unwrap();
    let (mut rand, mut grund, mut oben) = (std::collections::BTreeSet::new(), std::collections::BTreeSet::new(), 0xA0u8);
    for _ in 0..30 { std::thread::sleep(std::time::Duration::from_millis(400)); v.pause().unwrap(); let m = v.read_mem(0xD020, 2).unwrap(); rand.insert(m[0] & 15); grund.insert(m[1] & 15); oben = v.read_mem(0x38, 1).unwrap()[0]; v.cont().unwrap(); }
    v.stop();
    assert!(oben < 0xA0, "Obergrenze nicht abgesenkt: Seite {oben:02X}");
    assert!(rand.len() >= 4 && grund.len() >= 4, "Farben wechseln nicht: Rahmen {rand:?}, Hintergrund {grund:?}");
}
