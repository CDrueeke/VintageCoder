// SPDX-License-Identifier: GPL-3.0-or-later
//! Versionssperre (dev#83): **eine** Tabelle „Funktion → Komponente → Mindestversion“ für alles, was erst ab einer bestimmten Version der
//! angebundenen Komponente (VICE, Xemu, Ultimate-Firmware, …) geht, und die Prüfung dazu. Die Oberfläche sperrt betroffene Knöpfe, Ansichten und
//! Befehle **sichtbar** mit dem Grund aus [`Verfuegbar::text`]; der Kern ruft dieselbe Prüfung, bevor er einen Befehl an die Komponente schickt.
//!
//! Regeln:
//! - Andere Komponente als die geforderte (z. B. Rückblick mit Xemu): **gesperrt**, „Nicht verfügbar mit diesem Gerät“.
//! - Richtige Komponente, Version bekannt und zu alt: **gesperrt**, „Braucht VICE 3.10 oder neuer (gefunden: 3.7)“.
//! - Richtige Komponente, Version **unbekannt**: **nicht gesperrt**, aber mit Hinweis (die Funktion kann fehlschlagen).
//! - Die Versionen stammen aus Messungen (Messwerte E0): VICE-Binärmonitor 0x86 (CPU-Verlauf) gibt es erst ab 3.10, 3.9 und 3.7 antworten mit Fehler 0x83.

/// Angebundene Komponente, deren Version zählt
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Komponente { Vice, Xemu, Ultimate, Fujisan, Atari800, Mega65Usb, Unbekannt }

impl Komponente {
    /// Kennung für die Oberfläche
    pub fn id(self) -> &'static str { match self { Self::Vice => "vice", Self::Xemu => "xemu", Self::Ultimate => "ultimate", Self::Fujisan => "fujisan", Self::Atari800 => "atari800", Self::Mega65Usb => "mega65usb", Self::Unbekannt => "unknown" } }
    /// Name für Texte (Eigennamen, nicht übersetzt)
    pub fn name(self) -> &'static str { match self { Self::Vice => "VICE", Self::Xemu => "Xemu", Self::Ultimate => "Ultimate-Firmware", Self::Fujisan => "Fujisan", Self::Atari800 => "atari800", Self::Mega65Usb => "MEGA65 (USB)", Self::Unbekannt => "?" } }
}

/// Version als (Haupt, Neben), z. B. VICE 3.10 = (3, 10)
pub type Version = (u8, u8);
/// „3.10“
pub fn versionstext(v: Version) -> String { format!("{}.{}", v.0, v.1) }

/// Plattform, auf die sich eine Sperre beschränkt
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Plattform { Alle, Windows }

/// Eine Funktion, die eine Mindestversion einer Komponente braucht
#[derive(Debug, Clone, Copy)]
pub struct Funktion { pub id: &'static str, pub komponente: Komponente, pub ab: Version, pub plattform: Plattform }

/// Die Tabelle. Neue Sperren kommen hierher und sonst nirgends hin.
pub const FUNKTIONEN: &[Funktion] = &[
    // CPU-Verlauf (Binärmonitor 0x86): Rückblick und Takte (Konzept Debugger-Aufwertung, Ideen 7 und 9)
    Funktion { id: "rueckblick", komponente: Komponente::Vice, ab: (3, 10), plattform: Plattform::Alle },
    Funktion { id: "takte", komponente: Komponente::Vice, ab: (3, 10), plattform: Plattform::Alle },
    // Bild mit Strahl und „Was liegt dort?“: Maße des Rohbildes sind nur für 3.10 gemessen (`bildgeo.rs`)
    Funktion { id: "bild_strahl", komponente: Komponente::Vice, ab: (3, 10), plattform: Plattform::Alle },
    Funktion { id: "was_liegt_dort", komponente: Komponente::Vice, ab: (3, 10), plattform: Plattform::Alle },
    // Haltepunkt auf einer Rasterzeile: Bedingung `RL == $nn` über Monitorbefehl 0x22; VICE 3.9 stürzt bei Bedingungshaltepunkten ab (Messwerte E0), 3.7 trifft unzuverlässig
    Funktion { id: "rasterhalt", komponente: Komponente::Vice, ab: (3, 10), plattform: Plattform::Alle },
    // VICE 3.9 für Windows stürzt beim Einzelschritt über den Monitor ab (Zugriffsverletzung)
    Funktion { id: "einzelschritt", komponente: Komponente::Vice, ab: (3, 10), plattform: Plattform::Windows },
];

/// Die Funktion mit dieser Kennung
pub fn funktion(id: &str) -> Option<&'static Funktion> { FUNKTIONEN.iter().find(|f| f.id == id) }

/// Ergebnis der Prüfung
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verfuegbar {
    /// geht
    Ja,
    /// richtige Komponente, aber ihre Version ist nicht zu ermitteln: nicht gesperrt, mit Hinweis
    Unbekannt { komponente: Komponente, ab: Version },
    /// richtige Komponente, Version zu alt: gesperrt
    ZuAlt { komponente: Komponente, ab: Version, gefunden: Version },
    /// andere Komponente (anderes Gerät): gesperrt
    AndereKomponente { braucht: Komponente, ab: Version, gefunden: Komponente },
}

impl Verfuegbar {
    pub fn gesperrt(self) -> bool { matches!(self, Self::ZuAlt { .. } | Self::AndereKomponente { .. }) }
    pub fn hinweis(self) -> bool { matches!(self, Self::Unbekannt { .. }) }
    /// Grundtext in der aktuellen Sprache; `None`, wenn alles in Ordnung ist
    pub fn text(self) -> Option<String> {
        match self {
            Self::Ja => None,
            Self::Unbekannt { komponente, ab } => Some(vc_i18n::t!("sperre-version-unbekannt", komponente = komponente.name(), ab = versionstext(ab))),
            Self::ZuAlt { komponente, ab, gefunden } => Some(vc_i18n::t!("sperre-zu-alt", komponente = komponente.name(), ab = versionstext(ab), gefunden = versionstext(gefunden))),
            Self::AndereKomponente { braucht, gefunden, .. } => Some(vc_i18n::t!("sperre-anderes-geraet", komponente = braucht.name(), geraet = gefunden.name())),
        }
    }
}

/// Prüft eine Funktion gegen die angebundene Komponente. Unbekannte Kennung: `Ja` (nichts zu sperren). `windows`: läuft VintageCoder unter Windows?
pub fn pruefen_auf(id: &str, komponente: Komponente, version: Option<Version>, windows: bool) -> Verfuegbar {
    let Some(f) = funktion(id) else { return Verfuegbar::Ja };
    if f.plattform == Plattform::Windows && !windows { return Verfuegbar::Ja; }
    if komponente != f.komponente { return Verfuegbar::AndereKomponente { braucht: f.komponente, ab: f.ab, gefunden: komponente }; }
    match version { None => Verfuegbar::Unbekannt { komponente, ab: f.ab }, Some(v) if v < f.ab => Verfuegbar::ZuAlt { komponente, ab: f.ab, gefunden: v }, Some(_) => Verfuegbar::Ja }
}
/// Wie [`pruefen_auf`] für die Plattform, auf der VintageCoder läuft
pub fn pruefen(id: &str, komponente: Komponente, version: Option<Version>) -> Verfuegbar { pruefen_auf(id, komponente, version, cfg!(windows)) }

/// Alle Funktionen der Tabelle für die Oberfläche (Kennung → Ergebnis)
pub fn alle(komponente: Komponente, version: Option<Version>) -> Vec<(&'static str, Verfuegbar)> { FUNKTIONEN.iter().map(|f| (f.id, pruefen(f.id, komponente, version))).collect() }

#[cfg(test)]
mod tests {
    use super::*;
    use Komponente::*;
    #[test] fn zu_alte_vice_sperrt_mit_grund() {
        let v = pruefen_auf("rueckblick", Vice, Some((3, 7)), false);
        assert_eq!(v, Verfuegbar::ZuAlt { komponente: Vice, ab: (3, 10), gefunden: (3, 7) });
        assert!(v.gesperrt() && !v.hinweis());
        assert!(pruefen_auf("takte", Vice, Some((3, 9)), false).gesperrt());
        assert!(!pruefen_auf("takte", Vice, Some((3, 10)), false).gesperrt());
        assert!(!pruefen_auf("takte", Vice, Some((4, 0)), false).gesperrt(), "4.0 ist neuer als 3.10 (Zahlen, nicht Text)");
        assert!(!pruefen_auf("takte", Vice, Some((3, 11)), false).gesperrt());
    }
    #[test] fn rasterhalt_braucht_vice_3_10() {
        assert!(pruefen_auf("rasterhalt", Vice, Some((3, 9)), false).gesperrt(), "3.9 stürzt bei Bedingungshaltepunkten ab");
        assert!(pruefen_auf("rasterhalt", Vice, Some((3, 7)), false).gesperrt());
        assert!(!pruefen_auf("rasterhalt", Vice, Some((3, 10)), false).gesperrt());
        assert!(pruefen_auf("rasterhalt", Xemu, Some((9, 9)), false).gesperrt());
        assert!(pruefen_auf("rasterhalt", Vice, None, false).hinweis());
    }
    #[test] fn unbekannte_version_sperrt_nicht_aber_warnt() {
        let v = pruefen_auf("rueckblick", Vice, None, false);
        assert!(!v.gesperrt() && v.hinweis());
    }
    #[test] fn anderes_geraet_ist_gesperrt() {
        for k in [Xemu, Ultimate, Fujisan, Atari800, Mega65Usb, Unbekannt] { let v = pruefen_auf("rueckblick", k, Some((9, 9)), false); assert!(v.gesperrt(), "{k:?}"); assert!(matches!(v, Verfuegbar::AndereKomponente { .. })); }
    }
    #[test] fn einzelschritt_gilt_nur_unter_windows() {
        assert!(pruefen_auf("einzelschritt", Vice, Some((3, 9)), true).gesperrt());
        assert!(!pruefen_auf("einzelschritt", Vice, Some((3, 9)), false).gesperrt());
        assert!(!pruefen_auf("einzelschritt", Vice, Some((3, 10)), true).gesperrt());
    }
    #[test] fn unbekannte_kennung_sperrt_nichts() { assert_eq!(pruefen_auf("gibt-es-nicht", Xemu, None, true), Verfuegbar::Ja); }
    #[test] fn texte_nennen_komponente_version_und_fund() {
        let t = Verfuegbar::ZuAlt { komponente: Vice, ab: (3, 10), gefunden: (3, 7) }.text().unwrap();
        assert!(t.contains("VICE") && t.contains("3.10") && t.contains("3.7"), "{t}");
        let t = Verfuegbar::AndereKomponente { braucht: Vice, ab: (3, 10), gefunden: Ultimate }.text().unwrap();
        assert!(t.contains("VICE") && !t.contains("3.10") && t.contains("Ultimate"), "{t}");
        assert!(Verfuegbar::Ja.text().is_none());
    }
    #[test] fn tabelle_hat_keine_doppelten_kennungen() { let mut ids: Vec<_> = FUNKTIONEN.iter().map(|f| f.id).collect(); ids.sort(); let n = ids.len(); ids.dedup(); assert_eq!(ids.len(), n); }
}
