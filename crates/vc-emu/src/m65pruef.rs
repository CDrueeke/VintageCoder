// SPDX-License-Identifier: GPL-3.0-or-later
//! Prüfschritte für den Debugger am echten MEGA65 (`examples/m65probe.rs`, Plan `docs/handpruefung-mega65-debug.md`). Sie rufen dieselben
//! Adapterfunktionen auf wie die IDE und senden damit dieselben Zeilen. Bei einer unerwarteten Antwort brechen sie ab; das Schließen der
//! Verbindung nimmt dann den Haltepunkt zurück und setzt fort.
use crate::{Backend, Mega65, Regs, RunState};
use std::time::{Duration, Instant};

/// Testprogramm ab `$1800` (unterhalb von `$2000`, dort verdeckt die Speicherbelegung nichts):
/// `$1800 sei · $1801 lda #$00 · $1803 sta $1900 · $1806 inc $1900 · $1809 lda $1900 · $180C sta $d020 · $180F jmp $1806`
pub const TEST_PRG: [u8; 20] = [0x00, 0x18, 0x78, 0xA9, 0x00, 0x8D, 0x00, 0x19, 0xEE, 0x00, 0x19, 0xAD, 0x00, 0x19, 0x8D, 0x20, 0xD0, 0x4C, 0x06, 0x18];
const ZAEHLER: u16 = 0x1900;

/// 16 Byte ansehen: `M` mit der 28-Bit-Adresse (CPU-Sicht `777xxxx` oder der Speicher selbst)
fn block(m: &mut Mega65, addr: u32) -> Result<Vec<u8>, String> {
    let t = m.command(&format!("M {addr:07x}"))?;
    let h = t.lines().find_map(|l| l.trim().strip_prefix(':')?.split_once(':').map(|x| x.1)).ok_or_else(|| format!("keine Daten: {t:?}"))?;
    (0..h.len() / 2).map(|i| u8::from_str_radix(&h[2 * i..2 * i + 2], 16).map_err(|e| e.to_string())).collect()
}

fn erwarte(ok: bool, was: String) -> Result<(), String> { println!("{}: {was}", if ok { "OK" } else { "FEHLER" }); if ok { Ok(()) } else { Err(format!("abgebrochen: {was}")) } }

/// Steht die Maschine wirklich? Zwei Registerabfragen und der Zähler mit Abstand: gleich heißt angehalten
fn steht(m: &mut Mega65) -> Result<(bool, Regs, u8), String> {
    std::thread::sleep(Duration::from_millis(300));
    let (a, za) = (m.registers()?, m.read_mem(ZAEHLER, 1)?[0]);
    std::thread::sleep(Duration::from_millis(100));
    let (b, zb) = (m.registers()?, m.read_mem(ZAEHLER, 1)?[0]);
    Ok((a.pc == b.pc && za == zb, b, zb))
}

/// Wie die IDE auf den Halt warten
fn adapter_haelt(m: &mut Mega65, dauer: Duration) -> bool {
    let ende = Instant::now() + dauer;
    loop {
        if m.state() == RunState::Stopped { return true; }
        if Instant::now() > ende { return false; }
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn halt_bei(m: &mut Mega65, pc: u16, zaehler: u8) -> Result<(), String> {
    let (ruht, r, z) = steht(m)?;
    erwarte(ruht && r.pc == pc && z == zaehler, format!("angehalten={ruht}, PC ${:04X} (erwartet ${pc:04X}), Zähler {z} (erwartet {zaehler})", r.pc))?;
    erwarte(adapter_haelt(m, Duration::from_secs(2)), "der Adapter erkennt den Halt".into())
}

/// Nur lesen: CPU-Sicht und Speicher selbst vergleichen, laufend und angehalten
pub fn sicht(m: &mut Mega65, addr: u16) -> Result<(), String> {
    for angehalten in [false, true] {
        if angehalten { m.pause()?; }
        let r = m.registers()?;
        let (cpu, phys) = (block(m, 0x777_0000 + addr as u32)?, block(m, addr as u32)?);
        println!("{}: PC ${:04X}, {:?}; CPU-Sicht und Speicher {}", if angehalten { "angehalten" } else { "laufend" }, r.pc, r.extra, if cpu == phys { "gleich" } else { "VERSCHIEDEN" });
    }
    m.cont()
}

/// Ein Byte bei `$1900` über die CPU-Sicht schreiben und den alten Wert wiederherstellen
pub fn schreibsicht(m: &mut Mega65) -> Result<(), String> {
    m.pause()?;
    let alt = block(m, ZAEHLER as u32)?[0];
    let neu = if alt == 0x5A { 0xA5 } else { 0x5A };
    m.write_mem(ZAEHLER, &[neu])?;
    let (cpu, phys) = (block(m, 0x777_0000 + ZAEHLER as u32)?[0], block(m, ZAEHLER as u32)?[0]);
    m.command(&format!("s {:07x} {alt:02x}", ZAEHLER))?;
    let danach = block(m, ZAEHLER as u32)?[0];
    erwarte(danach == alt, format!("wiederhergestellt: {danach:02X} (vorher {alt:02X})"))?;
    erwarte(cpu == neu && phys == neu, format!("geschrieben {neu:02X}, CPU-Sicht {cpu:02X}, Speicher {phys:02X}"))?;
    m.cont()
}

/// Haltepunkt, weiter bis zum Haltepunkt, drei Einzelschritte, Haltepunkt zurücknehmen. Danach läuft die Testschleife weiter.
pub fn haltepunkt(m: &mut Mega65) -> Result<(), String> {
    m.load_prg(&TEST_PRG, 0x1800)?;
    m.set_breakpoint(0x1809)?;
    m.cont()?;
    // der Monitor hält VOR dem Befehl am Haltepunkt (`lda $1900`)
    halt_bei(m, 0x1809, 1)?;
    // Weiter wie die IDE: Einzelschritt über den Haltepunkt, dann `t0` (`t0` allein führt nur diesen Befehl aus und hält wieder, am Gerät gesehen)
    m.cont()?;
    halt_bei(m, 0x1809, 2)?;
    for pc in [0x180C, 0x180F, 0x1806] {
        m.step()?;
        let r = m.registers()?;
        erwarte(r.pc == pc, format!("Einzelschritt: PC ${:04X} (erwartet ${pc:04X})", r.pc))?;
    }
    m.clear_breakpoint(0x1809)?;
    m.cont()?;
    let (ruht, r, _) = steht(m)?;
    erwarte(!ruht, format!("läuft nach dem Zurücknehmen weiter (PC ${:04X})", r.pc))
}

/// Haltepunkt auf `jmp`: hält das Gerät, und wo steht der PC? Liefert, ob der Adapter den Halt erkennt (erwartet: ja; die Hardware hält hier erst am Sprungziel).
pub fn sprung(m: &mut Mega65) -> Result<bool, String> {
    m.load_prg(&TEST_PRG, 0x1800)?;
    m.set_breakpoint(0x180F)?;
    m.cont()?;
    let (ruht, r, z) = steht(m)?;
    erwarte(ruht && r.pc == 0x1806 && z == 1, format!("angehalten={ruht}, PC ${:04X} (erwartet $1806), Zähler {z} (erwartet 1)", r.pc))?;
    let erkannt = adapter_haelt(m, Duration::from_secs(1));
    println!("der Adapter erkennt den Halt: {}", if erkannt { "ja" } else { "nein" });
    m.clear_breakpoint(0x180F)?;
    m.pause()?;
    m.cont()?;
    Ok(erkannt)
}

/// Schreib-Beobachtung auf `$1900` im Einzelschritt: zwei Treffer (`sta`, dann `inc`)
pub fn beobachtung(m: &mut Mega65) -> Result<(), String> {
    m.load_prg(&TEST_PRG, 0x1800)?;
    m.command(&format!("s {:07x} 55", ZAEHLER))?;
    let id = m.set_watch(ZAEHLER, ZAEHLER, crate::WatchKind::Write)?;
    for (pc, wert) in [(0x1806u16, 0u8), (0x1809, 1)] {
        let beginn = Instant::now();
        m.cont()?;
        erwarte(adapter_haelt(m, Duration::from_secs(10)), format!("Treffer nach {:?}", beginn.elapsed()))?;
        let (r, z) = (m.registers()?, m.read_mem(ZAEHLER, 1)?[0]);
        erwarte(r.pc == pc && z == wert, format!("PC ${:04X} (erwartet ${pc:04X}), Wert {z:02X} (erwartet {wert:02X})", r.pc))?;
    }
    m.clear_watch(id)?;
    m.cont()
}

/// Wie der Debug-Start der IDE mit einem Haltepunkt: laden, `b`, starten, auf den Halt warten, CPU-Sicht am Haltepunkt zeigen
pub fn programm_haltepunkt(m: &mut Mega65, prg: &[u8], entry: u16, addr: u16) -> Result<(), String> {
    m.load_prg(prg, entry)?;
    m.set_breakpoint(addr)?;
    m.cont()?;
    erwarte(adapter_haelt(m, Duration::from_secs(5)), format!("Halt am Haltepunkt ${addr:04X} erkannt"))?;
    let r = m.registers()?;
    let ab = addr & 0xFFF0;
    let (cpu, phys) = (block(m, 0x777_0000 + ab as u32)?, block(m, ab as u32)?);
    println!("PC ${:04X}, {:?}; ab ${ab:04X} CPU-Sicht und Speicher {}", r.pc, r.extra, if cpu == phys { "gleich" } else { "VERSCHIEDEN (Halt in ROM oder anderer Belegung)" });
    m.clear_breakpoint(addr)?;
    m.cont()
}

/// Aufräumen nach einem Abbruch: Haltepunkt zurücknehmen und fortsetzen
pub fn frei(m: &mut Mega65) -> Result<(), String> {
    m.command("b ffff")?;
    m.command("t0")?;
    m.registers().map(|r| println!("PC ${:04X}", r.pc))
}
