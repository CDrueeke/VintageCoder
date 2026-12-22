// SPDX-License-Identifier: GPL-3.0-or-later
//! Takte (Konzept Debugger-Aufwertung, Idee 9): Auswertung des CPU-Verlaufs (VICE 0x86, ab 3.10) nach Routinen und Quellzeilen.
//!
//! Gerechnet wird nur mit dem **Taktzähler** der Einträge: ein Befehl hat gedauert, was bis zum Beginn des nächsten Befehls verging (so sind auch gestohlene
//! Takte der VIC-DMA und Interruptzyklen mitgezählt). Der **letzte** Eintrag hat keinen Nachfolger: er dauert bis `ende`, dem Taktzähler beim Halt (Takt des letzten Befehls plus seine Tabellentakte; ohne Angabe zählt er nicht). Ein Sprung des Zählers über
//! [`LUECKE`] Takte (z. B. nach einem Zurücksetzen des Emulators) ist keine Befehlsdauer und wird als Lücke gezählt, nicht verrechnet.
//! Takte gehören der Routine, in der der Befehl **steht**: ein Interrupt erscheint als eigene Zeile, nicht „in“ der unterbrochenen Routine.
use std::collections::HashMap;
use vc_emu::VerlaufEintrag;

/// Ein Zählersprung über so viele Takte gilt als Lücke (längster Befehl: 7 Takte, dazu gestohlene Takte der DMA: bis etwa 50)
pub const LUECKE: u64 = 1000;

/// Takte einer Routine im Fenster des Verlaufs
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RoutineTakte {
    /// Name der Routine; `None` = außerhalb des Programms aus dem Build (ROM, KERNAL, Daten)
    pub name: Option<String>,
    /// Adresse der Routine (Beginn)
    pub start: u16,
    /// wie oft der erste Befehl der Routine im Fenster ausgeführt wurde
    pub aufrufe: u32,
    pub befehle: u32, pub takte: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Auswertung {
    /// Takte vom ersten bis zum letzten Eintrag (mit Lücken)
    pub fenster: u64,
    /// davon Takte, die Befehlen zugeordnet wurden
    pub gezaehlt: u64,
    pub befehle: usize, pub luecken: usize,
    /// nach Takten absteigend
    pub routinen: Vec<RoutineTakte>,
    /// Takte je Quellzeile (Datei, Zeile ab 1)
    pub zeilen: HashMap<(String, usize), u64>,
}

/// Wertet den Verlauf aus (älteste zuerst). `routine` liefert zu einer Adresse Name und Beginn der Routine, `zeile` Datei und Zeile des Builds.
pub fn auswerten(eintraege: &[VerlaufEintrag], ende: Option<u64>, routine: &dyn Fn(u16) -> Option<(String, u16)>, zeile: &dyn Fn(u16) -> Option<(String, usize)>) -> Auswertung {
    let mut a = Auswertung { befehle: eintraege.len(), ..Default::default() };
    let (Some(erster), Some(letzter)) = (eintraege.first(), eintraege.last()) else { return a };
    a.fenster = ende.unwrap_or(letzter.takt).saturating_sub(erster.takt);
    // Die Suche nach Routine und Zeile ist je Adresse gleich: einmal je Adresse
    let mut gemerkt: HashMap<u16, (Option<(String, u16)>, Option<(String, usize)>)> = HashMap::new();
    let mut je: HashMap<Option<String>, RoutineTakte> = HashMap::new();
    for (i, e) in eintraege.iter().enumerate() {
        let (r, z) = gemerkt.entry(e.pc).or_insert_with(|| (routine(e.pc), zeile(e.pc))).clone();
        let eintrag = je.entry(r.as_ref().map(|x| x.0.clone())).or_insert_with(|| RoutineTakte { name: r.as_ref().map(|x| x.0.clone()), start: r.as_ref().map_or(0, |x| x.1), ..Default::default() });
        if r.as_ref().map_or(false, |x| x.1 == e.pc) { eintrag.aufrufe += 1; }
        let Some(bis) = eintraege.get(i + 1).map(|n| n.takt).or(ende) else { continue };
        let dauer = bis.wrapping_sub(e.takt);
        if bis < e.takt || dauer > LUECKE { a.luecken += 1; continue; }
        eintrag.befehle += 1; eintrag.takte += dauer; a.gezaehlt += dauer;
        if let Some(z) = z { *a.zeilen.entry(z).or_default() += dauer; }
    }
    a.routinen = je.into_values().collect();
    a.routinen.sort_by(|x, y| y.takte.cmp(&x.takte).then(x.name.cmp(&y.name)));
    a
}

#[cfg(test)]
mod tests {
    use super::*;
    fn e(pc: u16, takt: u64) -> VerlaufEintrag { VerlaufEintrag { pc, takt, ..Default::default() } }
    fn routine(pc: u16) -> Option<(String, u16)> { match pc { 0x1000..=0x10FF => Some(("main".into(), 0x1000)), 0x1100..=0x11FF => Some(("irq".into(), 0x1100)), _ => None } }
    fn zeile(pc: u16) -> Option<(String, usize)> { (pc >= 0x1000 && pc < 0x1200).then(|| ("a.asm".to_string(), 10 + (pc & 0xFF) as usize / 2)) }

    #[test] fn takte_gehoeren_der_routine_in_der_der_befehl_steht() {
        // main: $1000 (2 Takte), $1002 (3); dann Interrupt: irq $1100 (7), $1102 (4); zurück: main $1004 (2); danach ROM $E000 (6); letzter Eintrag ohne Nachfolger
        let v = [e(0x1000, 100), e(0x1002, 102), e(0x1100, 105), e(0x1102, 112), e(0x1004, 116), e(0xE000, 118), e(0x1006, 124)];
        let a = auswerten(&v, None, &routine, &zeile);
        assert_eq!((a.fenster, a.gezaehlt, a.befehle, a.luecken), (24, 24, 7, 0));
        let t = |n: Option<&str>| a.routinen.iter().find(|r| r.name.as_deref() == n).unwrap();
        assert_eq!((t(Some("main")).takte, t(Some("main")).aufrufe, t(Some("main")).befehle), (2 + 3 + 2, 1, 3));
        assert_eq!((t(Some("irq")).takte, t(Some("irq")).aufrufe), (7 + 4, 1));
        assert_eq!((t(None).takte, t(None).aufrufe), (6, 0), "außerhalb des Programms gibt es keine Aufrufe");
        assert_eq!(a.routinen[0].name.as_deref(), Some("irq"), "nach Takten absteigend");
        assert_eq!(a.routinen.iter().map(|r| r.takte).sum::<u64>(), a.gezaehlt);
    }
    #[test] fn aufrufe_zaehlen_den_ersten_befehl() {
        let v = [e(0x1100, 0), e(0x1102, 3), e(0x1100, 6), e(0x1102, 9), e(0x1100, 12), e(0x1000, 15)];
        let a = auswerten(&v, None, &routine, &zeile); assert_eq!(a.routinen.iter().find(|r| r.name.as_deref() == Some("irq")).unwrap().aufrufe, 3);
    }
    #[test] fn zeilen_summieren_ueber_alle_ausfuehrungen() {
        let v = [e(0x1000, 0), e(0x1002, 2), e(0x1000, 5), e(0x1002, 7), e(0x1004, 10)];
        let a = auswerten(&v, None, &routine, &zeile);
        assert_eq!(a.zeilen[&("a.asm".to_string(), 10)], 2 + 2, "Zeile 10 ($1000) lief zweimal je 2 Takte");
        assert_eq!(a.zeilen[&("a.asm".to_string(), 11)], 3 + 3);
        assert!(!a.zeilen.contains_key(&("a.asm".to_string(), 12)), "der letzte Eintrag hat keine Dauer");
    }
    #[test] fn sprung_des_zaehlers_ist_eine_luecke_keine_dauer() {
        let v = [e(0x1000, 10), e(0x1002, 12), e(0x1004, 5_000_000), e(0x1006, 5_000_003), e(0x1008, 5_000_004)];
        let a = auswerten(&v, None, &routine, &zeile);
        assert_eq!((a.luecken, a.gezaehlt), (1, 2 + 3 + 1));
        let v = [e(0x1000, 100), e(0x1002, 50), e(0x1004, 53)];   // Zähler läuft rückwärts (Reset): ebenfalls Lücke
        let a = auswerten(&v, None, &routine, &zeile); assert_eq!((a.luecken, a.gezaehlt), (1, 3));
    }
    #[test] fn der_letzte_befehl_dauert_bis_zum_halt() {
        let v = [e(0x1000, 0), e(0x1002, 2), e(0x1004, 5)];
        let a = auswerten(&v, Some(9), &routine, &zeile);
        assert_eq!((a.fenster, a.gezaehlt), (9, 9), "der letzte Befehl (4 Takte) zählt mit");
        assert_eq!(a.zeilen[&("a.asm".to_string(), 12)], 4);
        let b = auswerten(&v, None, &routine, &zeile); assert_eq!((b.fenster, b.gezaehlt), (5, 5));
    }
    #[test] fn leerer_und_einzelner_verlauf() {
        assert_eq!(auswerten(&[], None, &routine, &zeile), Auswertung::default());
        let a = auswerten(&[e(0x1000, 5)], None, &routine, &zeile); assert_eq!((a.befehle, a.fenster, a.gezaehlt), (1, 0, 0));
    }
}
