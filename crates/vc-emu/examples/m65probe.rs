// SPDX-License-Identifier: GPL-3.0-or-later
//! Gestufter Gerätetest für den MEGA65 über USB (siehe `docs/handpruefung-mega65-usb.md`). Jede gesendete Zeile und jede Antwort
//! wird gezeigt. Aufruf: `m65probe <Port> lesen | zeilen | schnell <Bytes> | zeigen <Hexadresse> | klein <Hexadresse> | halt | start <datei.prg>`
//! Debugger (`docs/handpruefung-mega65-debug.md`): `sicht <Hexadresse> | schreibsicht | haltepunkt | sprung | beobachtung |
//! programm-haltepunkt <datei.prg> <Hexadresse> | frei`
//! Fernsteuerung: `tastatur [Shift-Nr [Taste-Nr]]` drückt Shift und £ über die virtuellen Tasten $D615/$D616 (Standard 15 und 48 = C64-Matrixnummern, ungeprüft)
use std::time::Instant;
use vc_emu::{m65pruef, Backend, Mega65};

/// Einsprung aus dem BASIC-Starter (`SYS <Zahl>`), sonst die Ladeadresse
fn einsprung(prg: &[u8], lade: u16) -> u16 {
    let kopf = &prg[prg.len().min(2)..prg.len().min(16)];
    let Some(i) = kopf.iter().position(|b| *b == 0x9E) else { return lade };
    let zahl: String = kopf[i + 1..].iter().skip_while(|b| **b == b' ').take_while(|b| b.is_ascii_digit()).map(|b| *b as char).collect();
    zahl.parse().unwrap_or(lade)
}

/// Testbereich: Chip-RAM Bank 5 (dort wurde schon früher schreibend gemessen)
const ZIEL: u32 = 0x50000;

fn lesen(m: &mut Mega65, addr: u32, len: usize) -> Result<Vec<u8>, String> {
    let mut v = vec![];
    while v.len() < len {
        let t = m.command(&format!("M{:x}", addr as usize + v.len()))?;
        let vorher = v.len();
        for h in t.lines().filter_map(|l| l.trim().strip_prefix(':')?.split_once(':').map(|x| x.1)) {
            for i in 0..h.len() / 2 { v.push(u8::from_str_radix(&h[2 * i..2 * i + 2], 16).map_err(|e| e.to_string())?); }
        }
        if v.len() == vorher { return Err(format!("keine Daten: {t:?}")); }
    }
    v.truncate(len); Ok(v)
}

fn zeilen_schreiben(m: &mut Mega65, addr: u32, data: &[u8]) -> Result<(), String> {
    for (i, c) in data.chunks(16).enumerate() {
        let hex: Vec<String> = c.iter().map(|b| format!("{b:02x}")).collect();
        m.command(&format!("s{:x} {}", addr as usize + i * 16, hex.join(" ")))?;
    }
    Ok(())
}

fn lauf() -> Result<(), String> {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let [port, schritt, rest @ ..] = a.as_slice() else { return Err("Aufruf: m65probe <Port> lesen | zeilen | schnell <Bytes> | zeigen <Hexadresse> | klein <Hexadresse> | halt | start <datei.prg> | sicht <Hexadresse> | schreibsicht | haltepunkt | sprung | beobachtung | programm-haltepunkt <datei.prg> <Hexadresse> | frei | tastatur [Shift-Nr [Taste-Nr]]".into()) };
    std::env::set_var("VC_M65_LOG", "1");
    let mut m = Mega65::connect(port)?;
    match schritt.as_str() {
        "lesen" => { for c in ["?", "r", "m0801", "mffd3020", "M7772001", "M 7772001"] { m.command(c)?; } }
        "zeilen" => {
            // 256 Byte vorher und nachher vergleichen: zeigt auch, dass außerhalb der 16 Byte nichts verändert wurde
            let alt = lesen(&mut m, ZIEL, 256)?;
            let neu: Vec<u8> = (0..16).map(|i| 0xA0 + i).collect();
            // auch nach einem Fehler beim Schreiben oder Lesen wird wiederhergestellt
            let geschrieben = zeilen_schreiben(&mut m, ZIEL, &neu).and_then(|()| lesen(&mut m, ZIEL, 16));
            zeilen_schreiben(&mut m, ZIEL, &alt[..16])?;
            let danach = lesen(&mut m, ZIEL, 256)?;
            let gleich = geschrieben? == neu;
            println!("zeilenweise: {}", if gleich { "gleich" } else { "ABWEICHUNG" });
            println!("wiederhergestellt: {}", if danach == alt { "gleich" } else { "ABWEICHUNG" });
            if !gleich || danach != alt { return Err("Schritt zeilen fehlgeschlagen".into()); }
        }
        "schnell" => {
            let n: usize = rest.first().and_then(|s| s.parse().ok()).filter(|n| (1..=40960).contains(n)).ok_or("schnell <1…40960>")?;
            let neu: Vec<u8> = (0..n).map(|i| (i * 7 + i / 256) as u8).collect();
            let t = Instant::now();
            m.load_binary(ZIEL, &neu)?;
            let dauer = t.elapsed();
            let da = lesen(&mut m, ZIEL, n)?;
            let falsch = da.iter().zip(&neu).filter(|(x, y)| x != y).count();
            println!("binär: {n} Bytes in {dauer:?}, abweichende Bytes: {falsch}");
        }
        "zeigen" => { let a = rest.first().and_then(|s| u32::from_str_radix(s, 16).ok()).ok_or("zeigen <Hexadresse>")?; m.command(&format!("M{a:07x}"))?; }
        "klein" => { let a = rest.first().and_then(|s| u32::from_str_radix(s, 16).ok()).ok_or("klein <Hexadresse>")?; m.command(&format!("m{a:07x}"))?; }
        "halt" => { m.pause()?; m.registers()?; m.step()?; m.registers()?; m.cont()?; m.registers()?; }
        "start" => {
            let prg = std::fs::read(rest.first().ok_or("start <datei.prg>")?).map_err(|e| e.to_string())?;
            let lade = u16::from_le_bytes([*prg.first().ok_or("leer")?, *prg.get(1).ok_or("zu kurz")?]);
            // wie die IDE: ab $2001 startet BASIC selbst (RUN); sonst gilt der Einsprung aus dem BASIC-Starter bzw. die Ladeadresse
            let ziel = einsprung(&prg, lade);
            println!("Ladeadresse ${lade:04X}, Einsprung ${ziel:04X}, Start über {}", if lade == 0x2001 { "RUN" } else { "g" });
            m.load_prg(&prg, ziel)?;
            m.cont()?;
        }
        "sicht" => { let a = rest.first().and_then(|s| u16::from_str_radix(s, 16).ok()).ok_or("sicht <Hexadresse 0…FF00>")?; m65pruef::sicht(&mut m, a)?; }
        "schreibsicht" => m65pruef::schreibsicht(&mut m)?,
        "haltepunkt" => m65pruef::haltepunkt(&mut m)?,
        "sprung" => { m65pruef::sprung(&mut m)?; }
        "beobachtung" => m65pruef::beobachtung(&mut m)?,
        "programm-haltepunkt" => {
            let [datei, adresse] = rest else { return Err("programm-haltepunkt <datei.prg> <Hexadresse>".into()) };
            let prg = std::fs::read(datei).map_err(|e| e.to_string())?;
            let lade = u16::from_le_bytes([*prg.first().ok_or("leer")?, *prg.get(1).ok_or("zu kurz")?]);
            let a = u16::from_str_radix(adresse, 16).map_err(|e| e.to_string())?;
            m65pruef::programm_haltepunkt(&mut m, &prg, einsprung(&prg, lade), a)?;
        }
        "frei" => m65pruef::frei(&mut m)?,
        "tastatur" => {
            // Schreibt nur $D615/$D616 (virtuelle Tasten) und gibt sie mit $7F wieder frei; $D6E0 Bit 4 zeigt vorher/nachher, ob die Fernsteuerung an ist
            let nr = |i: usize, std: u8| rest.get(i).map_or(Ok(std), |s| s.parse::<u8>().map_err(|e| e.to_string()));
            let (shift, taste) = (nr(0, 15)?, nr(1, 48)?);
            if shift > 0x7E || taste > 0x7E { return Err("Tastennummern 0…126".into()); }
            let fern = |m: &mut Mega65| lesen(m, 0xFFD36E0, 1).map(|v| v[0]);
            let vor = fern(&mut m)?;
            println!("$D6E0 vorher: ${vor:02X}, Fernsteuerung (Bit 4): {}", if vor & 0x10 != 0 { "an" } else { "aus" });
            // auch nach einem Fehler werden die Tasten freigegeben
            let gedrueckt = m.command(&format!("sffd3615 {shift:02x} {taste:02x}"));
            std::thread::sleep(std::time::Duration::from_millis(500));
            let frei = m.command("sffd3615 7f 7f");
            let nach = fern(&mut m)?;
            println!("$D6E0 nachher: ${nach:02X}, Fernsteuerung (Bit 4): {}", if nach & 0x10 != 0 { "an" } else { "aus" });
            gedrueckt?; frei?;
        }
        s => return Err(format!("unbekannter Schritt {s}")),
    }
    m.detach();
    Ok(())
}

fn main() { if let Err(e) = lauf() { eprintln!("{e}"); std::process::exit(1); } }
