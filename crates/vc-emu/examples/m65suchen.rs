// SPDX-License-Identifier: GPL-3.0-or-later
//! Handprüfung MEGA65 über Ethernet, Schritt 1: nur lauschen. Sendet nichts. `cargo run -p vc-emu --example m65suchen [Sekunden] [Schnittstellennummer]`
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let sek: u64 = a.get(1).and_then(|s| s.parse().ok()).unwrap_or(15);
    let ifc: Option<u32> = a.get(2).and_then(|s| s.parse().ok());
    match vc_emu::m65eth::suchen(std::time::Duration::from_secs(sek), ifc) {
        Ok(adr) => println!("GEFUNDEN {adr}"),
        Err(e) => { println!("NICHTS: {e}"); std::process::exit(2); }
    }
}
