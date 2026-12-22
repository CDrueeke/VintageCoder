// SPDX-License-Identifier: GPL-3.0-or-later
//! Öffnen und Schließen der Zusatzfenster nacheinander (dev#116). „Gibt es das Fenster? Sonst bauen“ sind zwei Schritte, das Bauen dauert und das
//! Zerstören wirkt erst später. Befehle laufen aber auf mehreren Fäden gleichzeitig, und auch Tauri prüft die Kennung nicht in einem Schritt: Ohne
//! Reihenfolge entstehen zwei Fenster mit derselben Kennung (nur eines davon ist noch erreichbar) oder ein Fenster ohne Eintrag im Buch.
//! Darum erledigt ein eigener Faden diese Aufträge einzeln. Das ist keine Sperre: Der Hauptfaden wartet nie auf ihn (er reiht nur ein), und
//! Fensteraufrufe geschehen weiterhin ohne gehaltene Sperre. Reine Logik ohne Tauri (die Fenster stehen hinter [`Welt`], darum prüfbar).
use crate::docstore::Fehler;
use crate::fensterbuch::{Art, Buch};
use serde_json::Value;
use std::sync::mpsc::{channel, Sender};
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};
use std::thread::ThreadId;
use std::time::{Duration, Instant};

type Auftrag = Box<dyn FnOnce() + Send>;

/// Warteschlange mit einem Faden
pub struct Reihe { an: Sender<Auftrag>, faden: ThreadId }

/// Die Reihe des Programms
pub static REIHE: LazyLock<Reihe> = LazyLock::new(Reihe::neu);

impl Reihe {
    pub fn neu() -> Reihe {
        let (an, von) = channel::<Auftrag>();
        // eine Panik beendet den Auftrag, nicht die Reihe
        let faden = std::thread::spawn(move || for f in von { let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)); }).thread().id();
        Reihe { an, faden }
    }
    /// Ohne Warten (vom Hauptfaden aus: Er darf nie warten, denn das Bauen und Zerstören braucht ihn)
    pub fn einreihen(&self, f: impl FnOnce() + Send + 'static) { let _ = self.an.send(Box::new(f)); }
    /// Einreihen und auf das Ergebnis warten (nur von Befehlsfäden, nie vom Hauptfaden). Aus einem Auftrag heraus läuft `f` sofort
    pub fn ausfuehren<T: Send + 'static>(&self, f: impl FnOnce() -> T + Send + 'static) -> T {
        if std::thread::current().id() == self.faden { return f(); }
        let (an, von) = channel();
        self.einreihen(move || { let _ = an.send(f()); });
        von.recv().expect("Fensterauftrag abgebrochen")
    }
}

/// Die Fensteraufrufe
pub trait Welt {
    fn vorhanden(&self, art: Art) -> bool;
    fn vorholen(&self, art: Art);
    fn bauen(&self, art: Art) -> Result<(), Fehler>;
    /// Zerstören anstoßen (das Fenster verschwindet später)
    fn zerstoeren(&self, art: Art);
}

fn sperre(buch: &Mutex<Buch>) -> MutexGuard<'_, Buch> { buch.lock().unwrap_or_else(PoisonError::into_inner) }

/// Fenster zerstören und warten, bis seine Kennung frei ist: erst dann darf der nächste Auftrag „vorhanden“ fragen
fn weg(w: &impl Welt, art: Art) {
    if !w.vorhanden(art) { return; }
    w.zerstoeren(art);
    let bis = Instant::now() + Duration::from_secs(5);
    while w.vorhanden(art) && Instant::now() < bis { std::thread::sleep(Duration::from_millis(10)); }
}

/// Nur als Auftrag der Reihe. `true`: das Fenster war noch nicht im Buch
pub fn oeffnen(w: &impl Welt, buch: &Mutex<Buch>, art: Art, stand: Option<Value>) -> Result<bool, Fehler> {
    let neu = sperre(buch).oeffnen(art, stand);
    if w.vorhanden(art) { w.vorholen(art); }
    else if let Err(e) = w.bauen(art) {
        sperre(buch).schliessen(art);
        weg(w, art);   // halb gebaut: nicht ohne Eintrag stehen lassen
        return Err(e);
    }
    Ok(neu)
}

/// Nur als Auftrag der Reihe. Liefert den letzten Stand und das Dokument; `None`: die Art war nicht offen (ein übrig gebliebenes Fenster geht trotzdem)
pub fn schliessen(w: &impl Welt, buch: &Mutex<Buch>, art: Art, stand: Option<Value>) -> Option<(Value, Option<u64>)> {
    let (letzter, doc) = {
        let mut b = sperre(buch);
        b.geblieben.remove(&art);
        if let Some(s) = stand { b.merke(art, s); }
        let doc = b.dokument(art);
        (b.schliessen(art), doc)
    };
    weg(w, art);
    letzter.map(|l| (l, doc))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::collections::BTreeMap;
    use std::sync::Arc;

    /// Verhält sich wie Tauri: die Kennung wird erst nach dem Bauen eingetragen, Zerstören wirkt später und trifft nur das eingetragene Fenster
    #[derive(Clone, Default)]
    struct Falsch(Arc<Mutex<Schirm>>);
    #[derive(Default)]
    struct Schirm { eingetragen: BTreeMap<Art, u32>, fenster: BTreeMap<u32, Art>, zaehler: u32, bau_scheitert: bool }
    impl Falsch {
        fn s(&self) -> MutexGuard<'_, Schirm> { self.0.lock().unwrap() }
        fn anzahl(&self, art: Art) -> usize { self.s().fenster.values().filter(|a| **a == art).count() }
    }
    impl Welt for Falsch {
        fn vorhanden(&self, art: Art) -> bool { self.s().eingetragen.contains_key(&art) }
        fn vorholen(&self, _: Art) {}
        fn bauen(&self, art: Art) -> Result<(), Fehler> {
            if self.vorhanden(art) { return Err(Fehler::neu("fenster-fehler")); }
            std::thread::sleep(Duration::from_millis(30));
            let mut s = self.s();
            s.zaehler += 1; let n = s.zaehler; s.fenster.insert(n, art); s.eingetragen.insert(art, n);
            if s.bau_scheitert { return Err(Fehler::neu("fenster-fehler")); }
            Ok(())
        }
        fn zerstoeren(&self, art: Art) {
            let Some(n) = self.s().eingetragen.get(&art).copied() else { return };
            let w = self.clone();
            std::thread::spawn(move || { std::thread::sleep(Duration::from_millis(30)); let mut s = w.s(); s.fenster.remove(&n); if s.eingetragen.get(&art) == Some(&n) { s.eingetragen.remove(&art); } });
        }
    }

    #[derive(Clone)]
    struct Aufbau { reihe: Arc<Reihe>, welt: Falsch, buch: Arc<Mutex<Buch>> }
    impl Aufbau {
        fn neu() -> Aufbau { Aufbau { reihe: Arc::new(Reihe::neu()), welt: Falsch::default(), buch: Arc::default() } }
        fn auf(&self, art: Art, stand: Option<Value>) -> Result<bool, Fehler> { let a = self.clone(); self.reihe.ausfuehren(move || oeffnen(&a.welt, &a.buch, art, stand)) }
        fn zu(&self, art: Art) -> Option<(Value, Option<u64>)> { let a = self.clone(); self.reihe.ausfuehren(move || schliessen(&a.welt, &a.buch, art, None)) }
        fn spaeter(&self, ms: u64, f: impl FnOnce(Aufbau) + Send + 'static) -> std::thread::JoinHandle<()> { let a = self.clone(); std::thread::spawn(move || { std::thread::sleep(Duration::from_millis(ms)); f(a); }) }
        /// Ein Eintrag im Buch ⇔ genau ein Fenster
        fn stimmig(&self, art: Art) {
            std::thread::sleep(Duration::from_millis(80));
            let offen = sperre(&self.buch).ist_offen(art);
            assert_eq!(self.welt.anzahl(art), usize::from(offen), "{}: Eintrag im Buch und Fenster passen nicht zusammen", art.kennung());
        }
    }

    #[test] fn mehrfach_gleichzeitig_oeffnen_gibt_ein_fenster() {
        for art in [Art::Hilfe, Art::Sprites] {
            let a = Aufbau::neu();
            let f: Vec<_> = (0..6).map(|i| a.spaeter(i * 3, move |a| { a.auf(art, None).expect("öffnen"); })).collect();
            f.into_iter().for_each(|f| f.join().unwrap());
            assert_eq!(a.welt.anzahl(art), 1, "ein Fenster");
            assert!(a.zu(art).is_some()); a.stimmig(art);
            assert_eq!(a.welt.anzahl(art), 0, "und es lässt sich schließen");
        }
    }
    #[test] fn schliessen_waehrend_des_bauens_laesst_kein_fenster_uebrig() {
        let a = Aufbau::neu();
        let z = a.spaeter(10, |a| { a.zu(Art::Hilfe); });
        a.auf(Art::Hilfe, None).unwrap(); z.join().unwrap();
        a.stimmig(Art::Hilfe); assert_eq!(a.welt.anzahl(Art::Hilfe), 0);
    }
    #[test] fn sofort_wieder_oeffnen_gibt_ein_neues_fenster() {
        let a = Aufbau::neu();
        a.auf(Art::Sprites, Some(json!({ "docId": 7 }))).unwrap();
        assert_eq!(a.zu(Art::Sprites).map(|x| x.1), Some(Some(7)), "das Dokument geht mit zurück");
        a.auf(Art::Sprites, Some(json!({ "docId": 7 }))).unwrap();
        a.stimmig(Art::Sprites); assert_eq!(a.welt.anzahl(Art::Sprites), 1);
        assert_eq!(sperre(&a.buch).dokument(Art::Sprites), Some(7));
    }
    #[test] fn wildes_hin_und_her_bleibt_stimmig() {
        let a = Aufbau::neu();
        let f: Vec<_> = (0..24u64).map(|i| a.spaeter((i * 7) % 90, move |a| if i % 3 == 0 { a.zu(Art::Karten); } else { a.auf(Art::Karten, None).expect("öffnen"); })).collect();
        f.into_iter().for_each(|f| f.join().unwrap());
        a.stimmig(Art::Karten);
    }
    #[test] fn gescheitertes_bauen_laesst_weder_eintrag_noch_fenster() {
        let a = Aufbau::neu(); a.welt.s().bau_scheitert = true;
        assert!(a.auf(Art::Disk, None).is_err()); a.stimmig(Art::Disk); assert_eq!(a.welt.anzahl(Art::Disk), 0);
    }
    #[test] fn einreihen_wartet_nicht_und_eine_panik_haelt_die_reihe_nicht_an() {
        let r = Reihe::neu();
        let (an, von) = channel::<()>();
        r.einreihen(move || von.recv().unwrap());
        r.einreihen(|| panic!("Absicht"));   // kehrt zurück, obwohl der erste Auftrag noch wartet
        an.send(()).unwrap();
        assert_eq!(r.ausfuehren(|| 5), 5);
    }
}
