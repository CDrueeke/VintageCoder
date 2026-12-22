// SPDX-License-Identifier: GPL-3.0-or-later
//! CPU-Verlauf des VICE-Binärmonitors (Befehl 0x86, **erst ab VICE 3.10**): je ausgeführtem Befehl die Register vor dem Befehl, der Taktzähler und
//! die Befehlsbytes. **Keine** Speicherwerte. Grundlage für Rückblick (Idee 7, nur lesen) und Takte (Idee 9).
//!
//! **Gemessen** (E0, Windows-Sitzung; VICE 3.10): Anfrage = Speicherraum (1 Byte, 0 = Hauptspeicher) und Anzahl (4 Byte); Antwort = Anzahl (u32), je Eintrag:
//! Länge (u8, 47), Registerzahl (u16, 8), je Register Größe (u8), Kennung (u8), Wert (u16) für PC, A, X, Y, SP, FL, LIN, CYC; danach Taktzähler (u64),
//! Länge der Befehlsbytes (u8, immer 4) und die 4 Befehlsbytes. **Älteste zuerst.** `LIN`/`CYC` stehen im Eintrag immer auf `$FFFF` und werden nicht benutzt.
//! 8000 Einträge sind 384 004 Byte und brauchten 3 bis 17 ms (SDL2 unter Windows bis 61 ms).
//! **VICE liest die Anzahl nur als 16 Bit**: angefragt wird höchstens `min(MonitorChisLines, 65535)`, nie mehr als der Puffer groß ist
//! (VICE-Vorgabe `MonitorChisLines` = 8192; mehr angefragt als der Puffer hat, liefert unbrauchbar viele Einträge).

/// Vorgabe von VICE für die Größe des Verlaufspuffers (`MonitorChisLines`)
pub const PUFFER_VORGABE: u32 = 8192;
/// VICE liest die Anzahl der Anfrage nur als 16 Bit
pub const ANFRAGE_MAX: u32 = 65535;

/// Ein ausgeführter Befehl: Register **vor** dem Befehl, Taktzähler der CPU und die ersten vier Bytes ab dem PC
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Eintrag {
    pub pc: u16, pub a: u8, pub x: u8, pub y: u8, pub sp: u8, pub flags: u8,
    /// Taktzähler der CPU beim Beginn des Befehls (zählt seit dem Start des Emulators)
    pub takt: u64,
    /// die vier Bytes ab `pc` (der Befehl ist 1 bis 3 Bytes lang, der Rest gehört schon dem nächsten)
    pub bytes: [u8; 4],
}

/// Antwort auf 0x86: Einträge, **älteste zuerst**
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CpuVerlauf {
    pub eintraege: Vec<Eintrag>,
    /// Größe des Verlaufspuffers in VICE (`MonitorChisLines`); mehr Einträge gibt es nie
    pub puffer: u32,
    /// `false`: die Ressource ließ sich nicht lesen, `puffer` ist die Vorgabe 8192 (Annahme)
    pub puffer_bekannt: bool,
}

/// Wie viele Einträge höchstens angefragt werden dürfen: nie mehr als der Puffer, nie mehr als 16 Bit; ist der Puffer unbekannt, nie mehr als die Vorgabe
pub fn anfrage_menge(gewuenscht: usize, puffer: Option<u32>) -> u32 {
    let grenze = puffer.filter(|p| *p > 0).unwrap_or(PUFFER_VORGABE).min(ANFRAGE_MAX);
    (gewuenscht.min(ANFRAGE_MAX as usize) as u32).min(grenze)
}

/// Körper der Anfrage 0x86: Speicherraum 0, Anzahl (u32)
pub fn anfrage_koerper(menge: u32) -> Vec<u8> { let mut b = vec![0u8]; b.extend(menge.to_le_bytes()); b }

/// Antwort auf 0x86 lesen. `name` liefert zu einer Registerkennung den Namen (aus 0x83 des Rechners: `PC`, `A`, `X`, `Y`, `SP`, `FL`, …).
pub fn lesen(b: &[u8], name: &dyn Fn(u8) -> Option<String>) -> Result<Vec<Eintrag>, String> {
    if b.len() < 4 { return Err(vc_i18n::t!("emu-cpuverlauf-zu-kurz").into()); }
    let n = u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize;
    let mut out = Vec::with_capacity(n.min(ANFRAGE_MAX as usize));
    let mut p = 4usize;
    for i in 0..n {
        let kaputt = || vc_i18n::t!("emu-cpuverlauf-eintrag-unvollstaendig", i = i);
        let len = *b.get(p).ok_or_else(kaputt)? as usize;
        let e = b.get(p + 1..p + 1 + len).ok_or_else(kaputt)?;
        if e.len() < 2 { return Err(kaputt()); }
        let regs = u16::from_le_bytes([e[0], e[1]]) as usize;
        let ende_regs = 2 + regs * 4;
        // danach: Takt (8), Länge der Befehlsbytes (1), Befehlsbytes
        if e.len() < ende_regs + 9 { return Err(kaputt()); }
        let mut x = Eintrag::default();
        for r in 0..regs {
            let o = 2 + r * 4; let (gr, id, wert) = (e[o] as usize, e[o + 1], u16::from_le_bytes([e[o + 2], e[o + 3]]));
            if gr < 3 { continue; }
            match name(id).as_deref() { Some("PC") => x.pc = wert, Some("A") => x.a = wert as u8, Some("X") => x.x = wert as u8, Some("Y") => x.y = wert as u8, Some("SP") => x.sp = wert as u8, Some("FL") => x.flags = wert as u8, _ => {} }
        }
        x.takt = u64::from_le_bytes(e[ende_regs..ende_regs + 8].try_into().unwrap());
        let nb = (e[ende_regs + 8] as usize).min(4);
        let bytes = e.get(ende_regs + 9..ende_regs + 9 + nb).ok_or_else(kaputt)?;
        x.bytes[..nb].copy_from_slice(bytes);
        out.push(x);
        p += 1 + len;
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn name(id: u8) -> Option<String> { ["A", "X", "Y", "PC", "SP", "FL", "LIN", "CYC"].get(id as usize).map(|s| s.to_string()) }

    /// Ein Eintrag in der gemessenen Form (47 Bytes nach der Längenangabe): acht Register zu je (Größe 3, Kennung, Wert), Takt, vier Befehlsbytes
    pub fn eintrag(pc: u16, a: u8, x: u8, y: u8, sp: u8, fl: u8, takt: u64, bytes: [u8; 4]) -> Vec<u8> {
        let mut e = vec![47u8, 8, 0];
        // Kennungen wie in `name`: 0 = A, 1 = X, 2 = Y, 3 = PC, 4 = SP, 5 = FL, 6 = LIN, 7 = CYC
        for (id, v) in [(3u8, pc), (0, a as u16), (1, x as u16), (2, y as u16), (4, sp as u16), (5, fl as u16), (6, 0xFFFF), (7, 0xFFFF)] { e.extend([3, id]); e.extend(v.to_le_bytes()); }
        e.extend(takt.to_le_bytes()); e.push(4); e.extend(bytes); e
    }
    pub fn antwort(eintraege: &[Vec<u8>]) -> Vec<u8> { let mut b = (eintraege.len() as u32).to_le_bytes().to_vec(); for e in eintraege { b.extend(e); } b }

    #[test] fn ein_eintrag_hat_47_bytes_nach_der_laenge() { assert_eq!(eintrag(0x1000, 0, 0, 0, 0xFF, 0x24, 0, [0; 4]).len(), 48); }

    #[test] fn antwort_wird_gelesen_aelteste_zuerst() {
        let b = antwort(&[eintrag(0x1021, 0x80, 0x06, 0x00, 0xF0, 0x24, 1000, [0x69, 0x80, 0x85, 0x10]), eintrag(0x1023, 0x00, 0x06, 0x00, 0xF0, 0x25, 1002, [0x85, 0x10, 0xA5, 0x11])]);
        let v = lesen(&b, &name).unwrap();
        assert_eq!(v.len(), 2);
        assert_eq!(v[0], Eintrag { pc: 0x1021, a: 0x80, x: 6, y: 0, sp: 0xF0, flags: 0x24, takt: 1000, bytes: [0x69, 0x80, 0x85, 0x10] });
        assert_eq!((v[1].pc, v[1].flags, v[1].takt), (0x1023, 0x25, 1002));
    }
    #[test] fn leere_antwort_ist_leer() { assert_eq!(lesen(&antwort(&[]), &name).unwrap(), vec![]); }
    #[test] fn takt_ist_64_bit() {
        let t = 0x1_2345_6789_ABCDu64;
        assert_eq!(lesen(&antwort(&[eintrag(0, 0, 0, 0, 0, 0, t, [0; 4])]), &name).unwrap()[0].takt, t);
    }
    #[test] fn abgeschnittene_antwort_ist_ein_fehler_kein_absturz() {
        let mut b = antwort(&[eintrag(0x1000, 1, 2, 3, 4, 5, 6, [7; 4]), eintrag(0x1001, 1, 2, 3, 4, 5, 6, [7; 4])]);
        for kuerzer in [0usize, 3, 5, 20, 48, 49, 60, 95] { assert!(lesen(&b[..kuerzer.min(b.len() - 1)], &name).is_err(), "{kuerzer}"); }
        b.truncate(b.len() - 1);
        assert!(lesen(&b, &name).is_err());
        // behauptet mehr Einträge, als da sind
        let mut c = antwort(&[eintrag(0x1000, 1, 2, 3, 4, 5, 6, [7; 4])]); c[0] = 9;
        assert!(lesen(&c, &name).is_err());
    }
    #[test] fn unbekannte_registerkennungen_werden_uebergangen() {
        let b = antwort(&[eintrag(0x2000, 9, 8, 7, 6, 5, 4, [1, 2, 3, 4])]);
        let nur_pc = |id: u8| if id == 3 { Some("PC".to_string()) } else { None };
        let v = lesen(&b, &nur_pc).unwrap();
        assert_eq!((v[0].pc, v[0].a, v[0].x), (0x2000, 0, 0));
    }
    #[test] fn laenge_wird_nicht_ueberschritten_auch_bei_mehr_befehlsbytes_als_vier() {
        // ein Eintrag mit sechs angeblichen Befehlsbytes: die ersten vier zählen, der Rest wird übersprungen
        let mut e = eintrag(0x3000, 0, 0, 0, 0, 0, 7, [1, 2, 3, 4]); e[0] = 49; let l = e.len(); e[l - 5] = 6; e.extend([5, 6]);
        let v = lesen(&antwort(&[e, eintrag(0x3003, 0, 0, 0, 0, 0, 9, [0; 4])]), &name).unwrap();
        assert_eq!((v[0].bytes, v[1].pc), ([1, 2, 3, 4], 0x3003));
    }
    #[test] fn menge_der_anfrage_haelt_die_grenzen_ein() {
        assert_eq!(anfrage_menge(8000, Some(8192)), 8000);
        assert_eq!(anfrage_menge(100000, Some(8192)), 8192, "nie mehr als der Puffer");
        assert_eq!(anfrage_menge(100000, Some(200000)), 65535, "VICE liest nur 16 Bit");
        assert_eq!(anfrage_menge(20000, None), 8192, "Puffer unbekannt: nie mehr als die Vorgabe");
        assert_eq!(anfrage_menge(256, Some(100)), 100);
        assert_eq!(anfrage_menge(256, Some(0)), 256, "Null ist keine Größe: Vorgabe");
        assert_eq!(anfrage_koerper(8192), vec![0, 0x00, 0x20, 0, 0]);
    }
}
