// SPDX-License-Identifier: GPL-3.0-or-later
//! Zwei alte, getrennte MEGA65-Einträge (einer fest auf USB, einer fest auf Ethernet) zu **einem** Eintrag mit der Verbindung `auto`
//! zusammenführen (dev#105). Nur auf ausdrücklichen Wunsch: Ob beide dasselbe Gerät sind, kann das Programm nicht wissen.
//!
//! Widersprechen sich Werte, wird nicht geraten: [`konflikte`] nennt sie, [`zusammenfuehren`] verlangt für jeden eine Wahl.
//! Die Kennung des aufgehenden Eintrags bleibt in [`Machine::former_ids`] gültig, damit Projektdateien (auch nicht geöffnete), die sie
//! als Startziel nennen, weiter auf das Gerät zeigen.
use crate::mega65net::Link;
use crate::settings::{Machine, Settings};
use std::collections::BTreeMap;

/// Aus welchem der beiden Einträge ein widersprüchlicher Wert übernommen wird
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seite { Usb, Eth }

impl Seite {
    pub fn parse(s: &str) -> Option<Seite> { match s { "usb" => Some(Seite::Usb), "eth" => Some(Seite::Eth), _ => None } }
}

/// Ein Wert, in dem sich die beiden Einträge widersprechen. `feld` ist der Name des Felds in [`Machine`]; Ja/Nein steht als `true`/`false`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Konflikt { pub feld: &'static str, pub usb: String, pub eth: String }

#[derive(Debug, PartialEq, Eq)]
pub enum Fehler {
    /// Die Kennungen passen nicht: kein MEGA65-Eintrag fest auf USB bzw. fest auf Ethernet desselben Zielsystems
    Eintraege,
    /// Für diese Felder fehlt die Wahl
    Wahl(Vec<&'static str>),
}

/// Ist das ein MEGA65-Eintrag mit fest gewählter Verbindung `link`?
fn fest(m: &Machine, link: Link) -> bool { m.kind == "mega65" && !m.link_auto() && m.link_default() == link }

/// Die beiden Einträge zu den Kennungen, wenn sie zusammengeführt werden können
pub fn paar<'a>(s: &'a Settings, usb_id: &str, eth_id: &str) -> Result<(&'a Machine, &'a Machine), Fehler> {
    let finden = |id: &str, link| s.machines.iter().find(|m| m.id == id && fest(m, link));
    match (finden(usb_id, Link::Usb), finden(eth_id, Link::Eth)) { (Some(u), Some(e)) if u.system() == e.system() => Ok((u, e)), _ => Err(Fehler::Eintraege) }
}

/// Die Baudrate, die ein Feld bedeutet (leer = 2000000)
fn baud(v: &str) -> &str { if v.trim().is_empty() { "2000000" } else { v.trim() } }

/// Die Werte, für die es eine Wahl braucht.
///
/// Ein Feld gehört zu dem Weg, der es benutzt (Schnittstelle und Baudrate: USB; Netzwerkschnittstelle, Adresse und SD-Karte: Ethernet). Steht
/// beim anderen Eintrag nichts Eigenes (leer bzw. die Vorgabe), gilt der Wert des zuständigen. Name, Schnittstelle und Adresse: „leer“ ist
/// auf beiden Seiten keine Angabe.
pub fn konflikte(u: &Machine, e: &Machine) -> Vec<Konflikt> {
    let mut v = vec![];
    let mut neu = |feld, usb: &str, eth: &str| v.push(Konflikt { feld, usb: usb.to_string(), eth: eth.to_string() });
    let beide = |a: &str, b: &str| !a.trim().is_empty() && !b.trim().is_empty() && a.trim() != b.trim();
    if beide(&u.name, &e.name) { neu("name", u.name.trim(), e.name.trim()); }
    if beide(&u.device, &e.device) { neu("device", u.device.trim(), e.device.trim()); }
    if !e.baud.trim().is_empty() && baud(&u.baud) != baud(&e.baud) { neu("baud", u.baud.trim(), e.baud.trim()); }
    if !u.eth_iface.trim().is_empty() && u.eth_iface.trim() != e.eth_iface.trim() { neu("eth_iface", u.eth_iface.trim(), e.eth_iface.trim()); }
    if beide(&u.host, &e.host) { neu("host", u.host.trim(), e.host.trim()); }
    if !u.sd_dir.trim().is_empty() && u.sd_dir.trim() != e.sd_dir.trim() { neu("sd_dir", u.sd_dir.trim(), e.sd_dir.trim()); }
    if u.sd_overwrite && !e.sd_overwrite { neu("sd_overwrite", "true", "false"); }
    if u.run_after != e.run_after { neu("run_after", &u.run_after.to_string(), &e.run_after.to_string()); }
    v
}

/// Der gemeinsame Eintrag, wie er aus den beiden entsteht; Kennung und frühere Kennungen setzt [`zusammenfuehren`]. Fehlt für einen
/// Konflikt die Wahl, steht dort der Wert des zuständigen Eintrags (nur für die Vorschau).
pub fn ergebnis(u: &Machine, e: &Machine, wahl: &BTreeMap<String, Seite>) -> Machine {
    let k = konflikte(u, e);
    // gewählte Seite, sonst die zuständige; ohne Konflikt: die zuständige, wenn sie etwas angibt
    let gew = |feld: &str| if k.iter().any(|x| x.feld == feld) { wahl.get(feld).copied() } else { None };
    let text = |feld: &str, zustaendig: Seite, usb: &str, eth: &str| -> String {
        let von = |s: Seite| if s == Seite::Usb { usb } else { eth };
        match gew(feld) {
            Some(s) => von(s).trim().to_string(),
            None => { let v = von(zustaendig).trim(); if v.is_empty() && matches!(feld, "name" | "device" | "host") { von(if zustaendig == Seite::Usb { Seite::Eth } else { Seite::Usb }).trim().to_string() } else { v.to_string() } }
        }
    };
    let ja = |feld: &str, zustaendig: Seite, usb: bool, eth: bool| if gew(feld).unwrap_or(zustaendig) == Seite::Usb { usb } else { eth };
    Machine {
        name: text("name", Seite::Usb, &u.name, &e.name),
        device: text("device", Seite::Usb, &u.device, &e.device),
        baud: text("baud", Seite::Usb, &u.baud, &e.baud),
        eth_iface: text("eth_iface", Seite::Eth, &u.eth_iface, &e.eth_iface),
        host: text("host", Seite::Eth, &u.host, &e.host),
        password: if u.password.is_empty() { e.password.clone() } else { u.password.clone() },
        sd_dir: text("sd_dir", Seite::Eth, &u.sd_dir, &e.sd_dir),
        sd_overwrite: ja("sd_overwrite", Seite::Eth, u.sd_overwrite, e.sd_overwrite),
        run_after: ja("run_after", Seite::Usb, u.run_after, e.run_after),
        reset_before: u.reset_before || e.reset_before,
        link: "auto".into(), eth_on: true, link_start: String::new(), link_copy: String::new(), link_debug: String::new(),
        ..u.clone()
    }
}

/// Hat einer der beiden eigene Verbindungen je Aktion (die beim Zusammenführen entfallen)?
pub fn eigene_je_aktion(m: &Machine) -> bool { !(m.link_start.is_empty() && m.link_copy.is_empty() && m.link_debug.is_empty()) }

/// Nennt `start_on` diese Maschine (auch mit einer früheren Kennung)?
pub fn meint(start_on: &str, m: &Machine) -> bool { !start_on.is_empty() && (start_on == m.id || m.former_ids.iter().any(|f| f == start_on)) }

/// Führt die beiden Einträge zusammen; liefert die Kennung des gemeinsamen. Es bleibt die Kennung des USB-Eintrags, außer nur der
/// Ethernet-Eintrag ist als Startziel eingestellt. Startziele der Einstellungen werden auf den gemeinsamen Eintrag umgeschrieben.
pub fn zusammenfuehren(s: &mut Settings, usb_id: &str, eth_id: &str, wahl: &BTreeMap<String, Seite>) -> Result<String, Fehler> {
    let (u, e) = paar(s, usb_id, eth_id)?;
    let offen: Vec<&'static str> = konflikte(u, e).iter().map(|k| k.feld).filter(|f| !wahl.contains_key(*f)).collect();
    if !offen.is_empty() { return Err(Fehler::Wahl(offen)); }
    let genutzt = |m: &Machine| s.targets.iter().chain(&s.hidden_targets).any(|t| meint(&t.start_on, m));
    let (bleibt, geht) = if !genutzt(u) && genutzt(e) { (e.clone(), u.clone()) } else { (u.clone(), e.clone()) };
    let mut neu = ergebnis(u, e, wahl);
    neu.id = bleibt.id.clone();
    neu.target = bleibt.target.clone();
    neu.former_ids = bleibt.former_ids.clone();
    for id in std::iter::once(&geht.id).chain(&geht.former_ids) { if *id != neu.id && !neu.former_ids.contains(id) { neu.former_ids.push(id.clone()); } }
    for t in s.targets.iter_mut().chain(&mut s.hidden_targets) { if meint(&t.start_on, &geht) { t.start_on = neu.id.clone(); } }
    let id = neu.id.clone();
    // an der Stelle des ersten der beiden
    let pos = s.machines.iter().position(|m| m.id == bleibt.id || m.id == geht.id).unwrap_or(s.machines.len());
    s.machines.retain(|m| m.id != bleibt.id && m.id != geht.id);
    s.machines.insert(pos.min(s.machines.len()), neu);
    Ok(id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::targets::ProjectOverride;

    fn m(id: &str, link: &str) -> Machine { Machine { id: id.into(), name: "MEGA65".into(), kind: "mega65".into(), target: "mega65".into(), link: link.into(), ..Default::default() } }
    fn zwei() -> Settings {
        let mut s = Settings::default(); s.add_target("mega65");
        s.machines.push(Machine { device: "/dev/cu.a".into(), ..m("m1", "") });
        s.machines.push(Machine { eth_iface: "en0".into(), sd_dir: "SPIELE".into(), sd_overwrite: true, ..m("m2", "eth") });
        s
    }
    fn wahl(v: &[(&str, Seite)]) -> BTreeMap<String, Seite> { v.iter().map(|(f, s)| (f.to_string(), *s)).collect() }

    #[test]
    fn ohne_widerspruch_bleibt_jede_angabe() {
        let mut s = zwei();
        assert!(konflikte(&s.machines[0], &s.machines[1]).is_empty());
        assert_eq!(zusammenfuehren(&mut s, "m1", "m2", &BTreeMap::new()).as_deref(), Ok("m1"));
        assert_eq!(s.machines.len(), 1);
        let n = &s.machines[0];
        assert_eq!((n.link.as_str(), n.eth_on, n.device.as_str(), n.eth_iface.as_str(), n.sd_dir.as_str(), n.sd_overwrite, n.run_after), ("auto", true, "/dev/cu.a", "en0", "SPIELE", true, true));
        assert_eq!(n.former_ids, ["m2"]);
        assert_eq!(n.wege(), [Link::Usb, Link::Eth]);
    }

    #[test]
    fn widersprueche_werden_nicht_geraten() {
        let mut s = zwei();
        s.machines[1].name = "Netz".into(); s.machines[1].device = "/dev/cu.b".into(); s.machines[1].baud = "230400".into(); s.machines[1].run_after = false;
        s.machines[0].eth_iface = "en5".into(); s.machines[0].sd_dir = "ALT".into();
        let felder: Vec<&str> = konflikte(&s.machines[0], &s.machines[1]).iter().map(|k| k.feld).collect();
        assert_eq!(felder, ["name", "device", "baud", "eth_iface", "sd_dir", "run_after"]);
        let vorher = s.clone();
        assert_eq!(zusammenfuehren(&mut s, "m1", "m2", &wahl(&[("name", Seite::Eth)])), Err(Fehler::Wahl(vec!["device", "baud", "eth_iface", "sd_dir", "run_after"])));
        assert_eq!(s, vorher, "ohne vollständige Wahl ändert sich nichts");
        let w = wahl(&[("name", Seite::Eth), ("device", Seite::Usb), ("baud", Seite::Eth), ("eth_iface", Seite::Eth), ("sd_dir", Seite::Usb), ("run_after", Seite::Eth)]);
        zusammenfuehren(&mut s, "m1", "m2", &w).unwrap();
        let n = &s.machines[0];
        assert_eq!((n.name.as_str(), n.device.as_str(), n.baud.as_str(), n.eth_iface.as_str(), n.sd_dir.as_str(), n.run_after), ("Netz", "/dev/cu.a", "230400", "en0", "ALT", false));
    }

    #[test]
    fn leere_angabe_ist_beim_zustaendigen_weg_ein_wert() {
        // Ethernet „automatisch“ gegen ein liegen gebliebenes en5 am USB-Eintrag: fragen; 2000000 ist dasselbe wie leer
        let mut u = m("m1", ""); u.eth_iface = "en5".into(); let e = Machine { baud: "2000000".into(), ..m("m2", "eth") };
        assert_eq!(konflikte(&u, &e), [Konflikt { feld: "eth_iface", usb: "en5".into(), eth: String::new() }]);
        assert_eq!(ergebnis(&u, &e, &wahl(&[("eth_iface", Seite::Eth)])).eth_iface, "");
        // Schnittstelle nur am Ethernet-Eintrag eingetragen: sie bleibt
        let e2 = Machine { device: "/dev/cu.b".into(), ..m("m2", "eth") };
        assert_eq!(ergebnis(&m("m1", ""), &e2, &BTreeMap::new()).device, "/dev/cu.b");
    }

    #[test]
    fn startziele_und_projekte_zeigen_weiter_auf_das_geraet() {
        let mut s = zwei(); s.target_mut("mega65").unwrap().start_on = "m2".into();
        // nur Ethernet ist Startziel: seine Kennung bleibt
        assert_eq!(zusammenfuehren(&mut s, "m1", "m2", &BTreeMap::new()).as_deref(), Ok("m2"));
        assert_eq!(s.target("mega65").unwrap().start_on, "m2");
        // ein Projekt, das die andere Kennung nennt (auch ungeöffnet), trifft denselben Eintrag
        assert_eq!(s.machine("m1").map(|m| m.id.as_str()), Some("m2"));
        s.target_mut("mega65").unwrap().start_on.clear();
        let eff = s.with_overrides(&[ProjectOverride { system: "mega65".into(), default_emulator: String::new(), start_on: "m1".into() }]);
        assert_eq!(eff.start_machine("", "mega65").map(|m| m.id.as_str()), Some("m2"));
        assert_eq!(eff.start_machine("m1", "mega65").map(|m| m.id.as_str()), Some("m2"));
        // die alte Kennung wird nicht neu vergeben
        assert_eq!(s.add_machine("mega65", "mega65"), "m3");
        // Entfernen des gemeinsamen Eintrags löst auch Startziele mit alter Kennung
        s.target_mut("mega65").unwrap().start_on = "m1".into();
        s.remove_machine("m2");
        assert_eq!(s.target("mega65").unwrap().start_on, "");
    }

    #[test]
    fn frueheres_bleibt_ueber_speichern_erhalten() {
        let mut s = zwei(); zusammenfuehren(&mut s, "m1", "m2", &BTreeMap::new()).unwrap();
        let t = serde_json::to_string(&s).unwrap();
        assert!(t.contains("\"former_ids\":[\"m2\"]"), "{t}");
        assert_eq!(serde_json::from_str::<Settings>(&t).unwrap(), s);
        assert!(!serde_json::to_string(&zwei()).unwrap().contains("former_ids"), "ohne Zusammenführen kein neuer Schlüssel");
    }

    #[test]
    fn nur_passende_paare() {
        let mut s = zwei();
        s.machines.push(m("m3", "auto"));
        for (u, e) in [("m2", "m1"), ("m3", "m2"), ("m1", "m3"), ("m1", "m1"), ("m1", "gibt-es-nicht")] {
            assert_eq!(zusammenfuehren(&mut s, u, e, &BTreeMap::new()), Err(Fehler::Eintraege), "{u} {e}");
        }
        assert_eq!(s.machines.len(), 3);
    }
}
