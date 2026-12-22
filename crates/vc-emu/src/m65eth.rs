// SPDX-License-Identifier: GPL-3.0-or-later
//! MEGA65 über Ethernet: Paketformate und Suche nach dem Gerät (eigene Umsetzung, ohne Werkzeuge von mega65-tools).
//!
//! **UNGEPRÜFT:** nur gegen eine Attrappe im selben Prozess getestet, nicht an einem MEGA65. Die Formate stammen aus dem öffentlich
//! beschriebenen Ablauf von `mega65_ftp -e`; vor dem ersten Gerätetest gegen das Gerät prüfen.
//!
//! Ablauf: Fernsteuerung am Gerät einschalten (DIP-Schalter 2, dann Shift + £). Das Gerät sendet etwa einmal je Sekunde das UDP-Paket
//! `mega65` an `ff02::1` Port 4510 ([`suchen`]). Ein Paket mit dem Tastencode `$8000` ([`weckpaket`]) lässt den Hypervisor
//! `ETHLOAD.M65` von der SD-Karte laden; danach sind eingehende Pakete kleine Maschinenprogramme. Das Hilfsprogramm auf dem Gerät
//! beantwortet Anfragen `mreq` mit Antworten `mrsp` ([`anfrage`], [`ist_antwort`]).
use std::net::{Ipv6Addr, SocketAddr, SocketAddrV6, UdpSocket};
use std::time::{Duration, Instant};

/// UDP-Port des Geräts
pub const PORT: u16 = 4510;
/// Eigener Port beim Senden: ein späterer Lauf kann so mit einem noch laufenden Hilfsprogramm weiterreden
pub const LOKALER_PORT: u16 = 4511;
/// Tastencode, der den Hypervisor `ETHLOAD.M65` laden lässt
pub const TASTENCODE_LADEN: u16 = 0x8000;

/// Operationen des Hilfsprogramms (Byte 6 der Anfrage und der Antwort)
pub mod op { pub const SCHREIBEN: u8 = 0x02; pub const LESEN: u8 = 0x04; pub const SPEICHER_LESEN: u8 = 0x11; pub const EINHAENGEN: u8 = 0x12; pub const HALLO: u8 = 0xFD; pub const ENDE: u8 = 0xFF; }

/// Weckpaket: 128 Byte, ab Byte `$24` die Kennung `$65 "GS" "KEYCODE"` und der Tastencode (kleine Zahl zuerst)
pub fn weckpaket(code: u16) -> [u8; 128] {
    let mut p = [0u8; 128];
    p[0x24..0x2C].copy_from_slice(&[0x65, b'G', b'S', b'K', b'E', b'Y', b'C', b'O']);
    p[0x2C..0x2E].copy_from_slice(b"DE");
    p[0x2E..0x30].copy_from_slice(&code.to_le_bytes());
    p
}

/// Anfrage an das Hilfsprogramm: `mreq`, 16-Bit-Folgenummer (Byte 4 und 5, wird vom Sender eingesetzt), Operation, Nutzdaten
pub fn anfrage(operation: u8, nutzdaten: &[u8]) -> Vec<u8> {
    let mut p = Vec::with_capacity(7 + nutzdaten.len());
    p.extend_from_slice(b"mreq");
    p.extend_from_slice(&[0, 0, operation]);
    p.extend_from_slice(nutzdaten);
    p
}

/// Setzt die Folgenummer einer Anfrage (Byte 4 und 5)
pub fn folge_setzen(paket: &mut [u8], folge: u16) { if paket.len() >= 6 { paket[4..6].copy_from_slice(&folge.to_le_bytes()); } }

/// Folgenummer einer Anfrage oder Antwort
pub fn folge_von(paket: &[u8]) -> Option<u16> { (paket.len() >= 6).then(|| u16::from_le_bytes([paket[4], paket[5]])) }

/// Ist `paket` eine Antwort `mrsp` auf die Operation `operation`?
pub fn ist_antwort(paket: &[u8], operation: u8) -> bool { paket.len() >= 7 && &paket[..4] == b"mrsp" && paket[6] == operation }

/// Wartet auf die Meldung `mega65` eines Geräts im Fernsteuerungsmodus und liefert seine Adresse (IPv6, nur im lokalen Netz).
/// `schnittstelle`: nur diese Netzwerkschnittstelle (Nummer).
pub fn suchen(zeit: Duration, schnittstelle: Option<u32>) -> Result<SocketAddrV6, String> {
    let sock = UdpSocket::bind(SocketAddr::from((Ipv6Addr::UNSPECIFIED, PORT)))
        .map_err(|e| vc_i18n::t!("emu-m65eth-port-belegt", port = PORT, e = &e))?;
    suchen_auf(&sock, zeit, schnittstelle)
}

fn suchen_auf(sock: &UdpSocket, zeit: Duration, schnittstelle: Option<u32>) -> Result<SocketAddrV6, String> {
    let alle: Ipv6Addr = "ff02::1".parse().unwrap();
    match schnittstelle { Some(i) => { let _ = sock.join_multicast_v6(&alle, i); } None => for i in 1..64 { let _ = sock.join_multicast_v6(&alle, i); } }
    let ende = Instant::now() + zeit;
    let mut buf = [0u8; 1600];
    while Instant::now() < ende {
        let rest = ende.saturating_duration_since(Instant::now()).max(Duration::from_millis(1));
        sock.set_read_timeout(Some(rest.min(Duration::from_millis(200)))).map_err(|e| e.to_string())?;
        match sock.recv_from(&mut buf) {
            Ok((n, SocketAddr::V6(von))) if &buf[..n] == b"mega65" && schnittstelle.map_or(true, |i| von.scope_id() == i) => return Ok(von),
            Ok(_) => {}
            Err(e) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => {}
            Err(e) => return Err(e.to_string()),
        }
    }
    Err(vc_i18n::t!("emu-m65eth-nicht-gefunden").to_string())
}

/// Nummer einer Netzwerkschnittstelle: eine Zahl gilt unverändert, ein Name (z. B. `en0`) wird unter macOS und Linux aufgelöst
pub fn schnittstelle_nummer(name: &str) -> Option<u32> {
    let n = name.trim();
    if n.is_empty() { return None; }
    if let Ok(i) = n.parse::<u32>() { return Some(i); }
    #[cfg(unix)]
    { let c = std::ffi::CString::new(n).ok()?; let i = unsafe { libc::if_nametoindex(c.as_ptr()) }; return (i != 0).then_some(i); }
    #[cfg(not(unix))]
    { None }
}

/// Weckpaket an alle Geräte im lokalen Netz senden (`ff02::1`, nur über die Schnittstelle `scope_id`); danach 10 ms warten.
/// Das Gerät lädt daraufhin `ETHLOAD.M65` von seiner SD-Karte. Nur einmal senden, bevor `ETHLOAD` läuft.
pub fn wecken(scope_id: u32) -> Result<(), String> {
    let sock = UdpSocket::bind(SocketAddr::from((Ipv6Addr::UNSPECIFIED, 0))).map_err(|e| vc_i18n::t!("emu-m65eth-sendefehler", e = &e).to_string())?;
    let ziel = SocketAddrV6::new("ff02::1".parse().unwrap(), PORT, 0, scope_id);
    sock.send_to(&weckpaket(TASTENCODE_LADEN), SocketAddr::V6(ziel)).map_err(|e| vc_i18n::t!("emu-m65eth-sendefehler", e = &e).to_string())?;
    std::thread::sleep(Duration::from_millis(10));
    Ok(())
}

/// Sprungziel der BASIC-Zeile `SYS nnnn` am Anfang eines PRG (mit Ladeadresse in den ersten zwei Bytes), wenn es eine solche Zeile gibt
pub fn sys_ziel(prg: &[u8]) -> Option<u16> {
    let t = prg.get(2..)?;
    let i = t.iter().position(|b| *b == 0x9E)?;              // Token SYS
    if i > 6 { return None; }
    let ziffern: String = t[i + 1..].iter().skip_while(|b| **b == b' ').take_while(|b| b.is_ascii_digit()).map(|b| *b as char).collect();
    ziffern.parse::<u32>().ok().filter(|z| *z <= 0xFFFF).map(|z| z as u16)
}

/// Verbindung zum Geräteprogramm: nur Senden und Empfangen ganzer Pakete (UDP im Betrieb, eine Attrappe in den Tests)
pub trait Strecke {
    fn senden(&mut self, paket: &[u8]) -> std::io::Result<()>;
    /// Wartet höchstens `frist` auf ein Paket; `Ok(None)` bei Zeitüberschreitung
    fn empfangen(&mut self, frist: Duration) -> std::io::Result<Option<Vec<u8>>>;
}

/// UDP-Verbindung zu einem gefundenen Gerät
pub struct UdpStrecke { sock: UdpSocket, ziel: SocketAddrV6 }
impl UdpStrecke {
    /// Bindet den festen lokalen Port ([`LOKALER_PORT`]), damit das Gerät weiter antworten kann
    pub fn neu(ziel: SocketAddrV6) -> Result<UdpStrecke, String> {
        let sock = UdpSocket::bind(SocketAddr::from((Ipv6Addr::UNSPECIFIED, LOKALER_PORT)))
            .map_err(|e| vc_i18n::t!("emu-m65eth-port-belegt", port = LOKALER_PORT, e = &e))?;
        Ok(UdpStrecke { sock, ziel })
    }
}
impl Strecke for UdpStrecke {
    fn senden(&mut self, paket: &[u8]) -> std::io::Result<()> { self.sock.send_to(paket, SocketAddr::V6(self.ziel)).map(|_| ()) }
    fn empfangen(&mut self, frist: Duration) -> std::io::Result<Option<Vec<u8>>> {
        self.sock.set_read_timeout(Some(frist.max(Duration::from_millis(1))))?;
        let mut buf = vec![0u8; 2048];
        match self.sock.recv_from(&mut buf) {
            Ok((n, SocketAddr::V6(von))) if von.ip() == self.ziel.ip() => { buf.truncate(n); Ok(Some(buf)) }
            Ok(_) => Ok(None),
            Err(e) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => Ok(None),
            Err(e) => Err(e),
        }
    }
}

/// Einstellungen der Sitzung: Wartezeit je Versuch, Versuche, Fenster (gleichzeitig offene Anfragen)
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Zeiten { pub frist: Duration, pub versuche: u32, pub fenster: usize }
impl Default for Zeiten { fn default() -> Self { Zeiten { frist: Duration::from_millis(500), versuche: 6, fenster: 8 } } }

/// Anfragen an das Geräteprogramm mit Folgenummern, Wiederholung bei Verlust und einem Fenster offener Anfragen.
/// Läuft nur über [`Strecke`], also ohne Gerät testbar.
pub struct Sitzung<S: Strecke> { strecke: S, folge: u16, pub zeiten: Zeiten }
impl<S: Strecke> Sitzung<S> {
    pub fn neu(strecke: S) -> Sitzung<S> { Sitzung { strecke, folge: 1, zeiten: Zeiten::default() } }
    pub fn strecke(&mut self) -> &mut S { &mut self.strecke }

    /// Eine Anfrage senden und die Antwort mit gleicher Folgenummer und Operation abwarten (Nutzdaten der Antwort ab Byte 7)
    pub fn anfragen(&mut self, operation: u8, nutzdaten: &[u8]) -> Result<Vec<u8>, String> {
        let r = self.fenster(&[(operation, nutzdaten.to_vec())])?;
        Ok(r.into_iter().next().unwrap_or_default())
    }

    /// Nächste freie Folgenummer (1 bis 65535, dann wieder 1)
    pub fn naechste_folge(&mut self) -> u16 { let f = self.folge; self.folge = self.folge.wrapping_add(1).max(1); f }

    /// Mehrere Anfragen mit bis zu `zeiten.fenster` gleichzeitig offenen; Antworten in der Reihenfolge der Anfragen (Nutzdaten ab Byte 7)
    pub fn fenster(&mut self, anfragen: &[(u8, Vec<u8>)]) -> Result<Vec<Vec<u8>>, String> {
        let mut roh = Vec::with_capacity(anfragen.len());
        for (op, daten) in anfragen { let f = self.naechste_folge(); let mut p = anfrage(*op, daten); folge_setzen(&mut p, f); roh.push((f, p)); }
        let ops: Vec<u8> = anfragen.iter().map(|a| a.0).collect();
        let r = self.fenster_roh(&roh, &|antwort, folge, idx| folge_von(antwort) == Some(folge) && ist_antwort(antwort, ops[idx]))?;
        Ok(r.into_iter().map(|p| p[7..].to_vec()).collect())
    }

    /// Fertige Pakete `(Folgenummer, Paket)` senden, mit Wiederholung und Fenster; `passt(antwort, folge, index)` sagt, ob ein empfangenes
    /// Paket die Antwort auf das Paket `index` ist. Liefert die Antworten in der Reihenfolge der Pakete.
    pub fn fenster_roh(&mut self, pakete: &[(u16, Vec<u8>)], passt: &dyn Fn(&[u8], u16, usize) -> bool) -> Result<Vec<Vec<u8>>, String> {
        struct Offen { idx: usize, folge: u16, versuche: u32, gesendet: Instant }
        let mut antworten: Vec<Option<Vec<u8>>> = vec![None; pakete.len()];
        let mut offen: Vec<Offen> = vec![];
        let mut naechste = 0usize;
        let fenster = self.zeiten.fenster.max(1);
        while antworten.iter().any(Option::is_none) {
            while offen.len() < fenster && naechste < pakete.len() {
                let (folge, paket) = &pakete[naechste];
                self.strecke.senden(paket).map_err(|e| vc_i18n::t!("emu-m65eth-sendefehler", e = &e).to_string())?;
                offen.push(Offen { idx: naechste, folge: *folge, versuche: 1, gesendet: Instant::now() });
                naechste += 1;
            }
            let jetzt = Instant::now();
            let rest = offen.iter().map(|o| (o.gesendet + self.zeiten.frist).saturating_duration_since(jetzt)).min().unwrap_or(self.zeiten.frist);
            if let Some(p) = self.strecke.empfangen(rest).map_err(|e| e.to_string())? {
                if let Some(pos) = offen.iter().position(|o| passt(&p, o.folge, o.idx)) {
                    let o = offen.remove(pos);
                    antworten[o.idx] = Some(p);
                }
            }
            let jetzt = Instant::now();
            for o in offen.iter_mut() {
                if jetzt.duration_since(o.gesendet) >= self.zeiten.frist {
                    if o.versuche >= self.zeiten.versuche {
                        return Err(vc_i18n::t!("emu-m65eth-keine-antwort", n = o.versuche, op = format!("{}", o.folge)).to_string());
                    }
                    self.strecke.senden(&pakete[o.idx].1).map_err(|e| vc_i18n::t!("emu-m65eth-sendefehler", e = &e).to_string())?;
                    o.versuche += 1; o.gesendet = Instant::now();
                }
            }
        }
        Ok(antworten.into_iter().map(|a| a.unwrap_or_default()).collect())
    }
}

/// Die Ethlets: kleine Programme im Nutzteil eines UDP-Pakets, die `ETHLOAD.M65` auf dem Gerät ausführt (Quellen: `data/mega65/ethlets/*.asm`,
/// übersetzte Fassung: `crates/vc-emu/ethlets/*.bin`; ein Test in `vc-cli` prüft, dass beides und die Lagen unten übereinstimmen).
pub mod ethlet {
    /// Länge des Nutzteils jedes Ethlet-Pakets (der Rahmen ist 62 + 1280 Byte lang)
    pub const NUTZTEIL: usize = 1280;
    /// Folgenummer (16 Bit, kleine Zahl zuerst) und Beginn der Daten im Nutzteil
    pub const FOLGE: usize = 0xBE;
    pub const DATEN: usize = 0xC0;
    pub const MAX_DATEN: usize = 1024;
    /// Kennungen (zweites Byte jedes Ethlets, hinter dem Befehl `LDA #`)
    pub const KENNUNG_ECHO: u8 = 0x01;
    pub const KENNUNG_SCHREIBEN: u8 = 0x02;
    pub const KENNUNG_SPRINGEN: u8 = 0x03;
    pub const KENNUNG_BASICSTART: u8 = 0x04;
    /// Anfang des BASIC-Programms im MEGA65-Modus: nur solche Programme lassen sich „wie nach RUN“ starten
    pub const BASIC65_START: u16 = 0x2001;
    /// Lage der Felder im Ethlet „schreiben“ (Byte-Abstand vom Anfang des Nutzteils)
    pub const SCHREIBEN_ZIEL_MB: usize = 0x12;
    pub const SCHREIBEN_ANZAHL: usize = 0x16;
    pub const SCHREIBEN_ZIEL_ADR: usize = 0x1B;
    pub const SCHREIBEN_ZIEL_BANK: usize = 0x1D;
    /// Lage des Sprungziels (Operand des JMP) im Ethlet „springen“
    pub const SPRINGEN_ZIEL: usize = 0x9F;
    /// Lage von Programmende und RUN-Wunsch im Ethlet „basicstart“
    pub const BASICSTART_ENDE: usize = 0x199;
    pub const BASICSTART_RUN: usize = 0x19B;
    /// SD-Karte und Einhängen (Quellen `sdlesen.asm`, `sdschreiben.asm`, `einhaengen.asm`; UNGEPRÜFT)
    pub const KENNUNG_SDLESEN: u8 = 0x05;
    pub const KENNUNG_SDSCHREIBEN: u8 = 0x06;
    pub const KENNUNG_EINHAENGEN: u8 = 0x07;
    /// Lage der Felder: Sektornummer, dieselbe invertiert; nur beim Schreiben der erlaubte Bereich und die Prüfsumme der Daten
    pub const SD_SEKTOR: usize = 0x05;
    pub const SD_GEGENSEKTOR: usize = 0x09;
    pub const SD_ERSTER: usize = 0x0D;
    pub const SD_LETZTER: usize = 0x11;
    pub const SD_PRUEFSUMME: usize = 0x15;
    /// Antwortfelder: Ergebnis (0 = gut, der PC schickt $FF), Zustand der Karte, Fehlercode des Hypervisors
    pub const SD_ERGEBNIS: usize = 0x2C0;
    pub const SD_KARTE: usize = 0x2C1;
    pub const EINHAENGEN_FEHLER: usize = 0x2C2;
    pub const CODE_SDLESEN: &[u8] = include_bytes!("../ethlets/sdlesen.bin");
    pub const CODE_SDSCHREIBEN: &[u8] = include_bytes!("../ethlets/sdschreiben.bin");
    pub const CODE_EINHAENGEN: &[u8] = include_bytes!("../ethlets/einhaengen.bin");
    /// Wie [`CODE_EINHAENGEN`], aber in Laufwerk 1 (Einheit 9; `einhaengen9.asm`, UNGEPRÜFT)
    pub const CODE_EINHAENGEN9: &[u8] = include_bytes!("../ethlets/einhaengen9.bin");
    /// Wie [`CODE_EINHAENGEN`], wechselt vorher in einen Ordner (`einhaengenordner.asm`, UNGEPRÜFT)
    pub const CODE_EINHAENGEN_ORDNER: &[u8] = include_bytes!("../ethlets/einhaengenordner.bin");
    pub const CODE_EINHAENGEN_ORDNER9: &[u8] = include_bytes!("../ethlets/einhaengenordner9.bin");
    /// Ergebnisbyte: in den Ordner ließ sich nicht wechseln
    pub const ERGEBNIS_ORDNER: u8 = 0x07;
    /// Lagen im Nutzteil: Zahl der Ordnerebenen und ihre Namen (je 16 Byte); der Dateiname liegt bei [`DATEN`]
    pub const ORDNER_ZAHL: usize = DATEN + 0x10;
    pub const ORDNER: usize = DATEN + 0x20;
    pub const CODE_ECHO: &[u8] = include_bytes!("../ethlets/echo.bin");
    pub const CODE_SCHREIBEN: &[u8] = include_bytes!("../ethlets/schreiben.bin");
    pub const CODE_SPRINGEN: &[u8] = include_bytes!("../ethlets/springen.bin");
    pub const CODE_BASICSTART: &[u8] = include_bytes!("../ethlets/basicstart.bin");

    fn grundpaket(code: &[u8]) -> Vec<u8> { let mut p = vec![0u8; NUTZTEIL]; p[..code.len()].copy_from_slice(code); p }
    fn folge_von(p: &[u8]) -> u16 { u16::from_le_bytes([p[FOLGE], p[FOLGE + 1]]) }
    pub(super) fn folge_des(p: &[u8]) -> Option<u16> { (p.len() == NUTZTEIL).then(|| folge_von(p)) }
    pub(super) fn folge_einsetzen(p: &mut [u8], folge: u16) { p[FOLGE..FOLGE + 2].copy_from_slice(&folge.to_le_bytes()); }

    /// Paket „Echo“
    pub fn echo() -> Vec<u8> { grundpaket(CODE_ECHO) }
    /// Paket „schreiben“: `daten` (höchstens 1024 Byte) an die 28-Bit-Adresse `adresse`; darf keine Megabytegrenze überschreiten
    pub fn schreiben(adresse: u32, daten: &[u8]) -> Result<Vec<u8>, String> {
        if daten.is_empty() || daten.len() > MAX_DATEN { return Err(format!("{} Byte", daten.len())); }
        if adresse > 0x0FFF_FFFF || (adresse >> 20) != ((adresse + daten.len() as u32 - 1) >> 20) { return Err(format!("{adresse:#X}")); }
        let mut p = grundpaket(CODE_SCHREIBEN);
        p[SCHREIBEN_ZIEL_MB] = (adresse >> 20) as u8;
        p[SCHREIBEN_ANZAHL..SCHREIBEN_ANZAHL + 2].copy_from_slice(&(daten.len() as u16).to_le_bytes());
        p[SCHREIBEN_ZIEL_ADR..SCHREIBEN_ZIEL_ADR + 2].copy_from_slice(&(adresse as u16).to_le_bytes());
        p[SCHREIBEN_ZIEL_BANK] = ((adresse >> 16) & 0x0F) as u8;
        p[DATEN..DATEN + daten.len()].copy_from_slice(daten);
        Ok(p)
    }
    fn sd_paket(code: &[u8], sektor: u32) -> Vec<u8> {
        let mut p = grundpaket(code);
        p[SD_SEKTOR..SD_SEKTOR + 4].copy_from_slice(&sektor.to_le_bytes());
        p[SD_GEGENSEKTOR..SD_GEGENSEKTOR + 4].copy_from_slice(&(!sektor).to_le_bytes());
        p
    }
    /// Summe und Summe der Summen (je modulo 256), wie sie das Ethlet „Sektor schreiben“ nachrechnet
    pub fn pruefsumme(daten: &[u8]) -> [u8; 2] {
        let (a, b) = daten.iter().fold((0u8, 0u8), |(a, b), x| { let a = a.wrapping_add(*x); (a, b.wrapping_add(a)) });
        [a, b]
    }
    /// Paket „Sektor lesen“
    pub fn sd_lesen(sektor: u32) -> Vec<u8> { sd_paket(CODE_SDLESEN, sektor) }
    /// Paket „Sektor schreiben“ (`daten`: 512 Byte); das Gerät schreibt nur zwischen `erster` und `letzter` und nie Sektor 0
    pub fn sd_schreiben(sektor: u32, daten: &[u8], erster: u32, letzter: u32) -> Vec<u8> {
        let mut p = sd_paket(CODE_SDSCHREIBEN, sektor);
        p[SD_ERSTER..SD_ERSTER + 4].copy_from_slice(&erster.to_le_bytes());
        p[SD_LETZTER..SD_LETZTER + 4].copy_from_slice(&letzter.to_le_bytes());
        p[DATEN..DATEN + 512].copy_from_slice(&daten[..512]);
        p[SD_PRUEFSUMME..SD_PRUEFSUMME + 2].copy_from_slice(&pruefsumme(&daten[..512]));
        p
    }
    /// Paket „Einhängen“ (`name`: 8.3 in Großbuchstaben, höchstens 12 Zeichen) in Laufwerk 8 oder 9
    pub fn einhaengen(ordner: &[String], name: &str, laufwerk: u8) -> Vec<u8> {
        // die oberste Ebene behält das am Gerät geprüfte Ethlet
        let mut p = grundpaket(match (ordner.is_empty(), laufwerk) {
            (true, 9) => CODE_EINHAENGEN9, (true, _) => CODE_EINHAENGEN,
            (false, 9) => CODE_EINHAENGEN_ORDNER9, (false, _) => CODE_EINHAENGEN_ORDNER,
        });
        let n = name.len().min(15);
        p[DATEN..DATEN + n].copy_from_slice(&name.as_bytes()[..n]);
        if !ordner.is_empty() {
            p[ORDNER_ZAHL] = ordner.len() as u8;
            for (i, t) in ordner.iter().enumerate() {
                let n = t.len().min(15);
                p[ORDNER + 16 * i..ORDNER + 16 * i + n].copy_from_slice(&t.as_bytes()[..n]);
            }
        }
        p
    }
    /// Paket „BASIC-Start“: Kaltstart, danach Programmende `ende` setzen und bei `run` das Kommando RUN auslösen
    pub fn basicstart(ende: u16, run: bool) -> Vec<u8> {
        let mut p = grundpaket(CODE_BASICSTART);
        p[BASICSTART_ENDE..BASICSTART_ENDE + 2].copy_from_slice(&ende.to_le_bytes());
        p[BASICSTART_RUN] = run as u8;
        p
    }
    /// Paket „springen“ zur 16-Bit-Adresse `ziel`
    pub fn springen(ziel: u16) -> Vec<u8> {
        let mut p = grundpaket(CODE_SPRINGEN);
        p[SPRINGEN_ZIEL..SPRINGEN_ZIEL + 2].copy_from_slice(&ziel.to_le_bytes());
        p
    }
}

/// Programme auf den MEGA65 laden: Ethlets schicken, Bestätigung (Echo des ganzen Nutzteils) abwarten
pub struct Lader<S: Strecke> { pub sitzung: Sitzung<S> }
impl<S: Strecke> Lader<S> {
    pub fn neu(strecke: S) -> Lader<S> { Lader { sitzung: Sitzung::neu(strecke) } }

    /// Lebenszeichen: Echo-Ethlet senden und auf das Echo warten
    pub fn anpingen(&mut self) -> Result<(), String> { self.senden(&[ethlet::echo()]).map(|_| ()) }

    /// Nutzteile senden (Folgenummer wird eingesetzt) und die Echos abwarten; das Echo muss mit dem Gesendeten übereinstimmen
    fn senden(&mut self, pakete: &[Vec<u8>]) -> Result<usize, String> {
        let mut roh: Vec<(u16, Vec<u8>)> = Vec::with_capacity(pakete.len());
        for p in pakete { let f = self.sitzung.naechste_folge(); let mut q = p.clone(); ethlet::folge_einsetzen(&mut q, f); roh.push((f, q)); }
        let gesendet: Vec<Vec<u8>> = roh.iter().map(|(_, p)| p.clone()).collect();
        let r = self.sitzung.fenster_roh(&roh, &|antwort, folge, _| ethlet::folge_des(antwort) == Some(folge))?;
        for (a, g) in r.iter().zip(gesendet.iter()) { if a != g { return Err(vc_i18n::t!("emu-m65eth-echo-abweichend").to_string()); } }
        Ok(r.len())
    }

    /// `daten` ab `adresse` (28 Bit) in den Speicher des MEGA65 schreiben; Stücke zu 1024 Byte, an Megabytegrenzen geteilt, mit Fenster
    pub fn schreiben(&mut self, adresse: u32, daten: &[u8]) -> Result<(), String> {
        let mut pakete = vec![]; let mut a = adresse; let mut rest = daten;
        while !rest.is_empty() {
            let bis_grenze = (0x10_0000 - (a & 0x000F_FFFF)) as usize;
            let n = rest.len().min(ethlet::MAX_DATEN).min(bis_grenze);
            pakete.push(ethlet::schreiben(a, &rest[..n]).map_err(|e| e)?);
            a += n as u32; rest = &rest[n..];
        }
        self.senden(&pakete).map(|_| ())
    }

    /// Zu einer 16-Bit-Adresse springen (das Gerät antwortet noch, bevor es springt)
    pub fn springen(&mut self, ziel: u16) -> Result<(), String> { self.senden(&[ethlet::springen(ziel)]).map(|_| ()) }

    /// Ein bereits ab $2001 geschriebenes Programm an BASIC 65 übergeben: Kaltstart, auf Wunsch mit RUN (das Gerät antwortet vorher)
    pub fn basicstart(&mut self, ende: u16, run: bool) -> Result<(), String> { self.senden(&[ethlet::basicstart(ende, run)]).map(|_| ()) }

    /// PRG laden und bei BASIC-65-Programmen (ab $2001) über den Kaltstart übergeben, bei `run` mit RUN; andere Ladeadressen werden nur
    /// bei `run` zur SYS-Adresse angesprungen. Liefert die Ladeadresse.
    pub fn programm(&mut self, prg: &[u8], run: bool) -> Result<u16, String> {
        let ladeadresse = self.prg_laden(prg)?;
        if ladeadresse == ethlet::BASIC65_START {
            let ende = u16::try_from(ladeadresse as usize + prg.len() - 2).map_err(|_| vc_i18n::t!("emu-m65eth-prg-zu-kurz").to_string())?;
            self.basicstart(ende, run)?;
        } else if run {
            if let Some(ziel) = sys_ziel(prg) { self.springen(ziel)?; }
        }
        Ok(ladeadresse)
    }

    /// PRG (mit Ladeadresse in den ersten zwei Bytes) in den Speicher schreiben; liefert die Ladeadresse
    pub fn prg_laden(&mut self, prg: &[u8]) -> Result<u16, String> {
        if prg.len() < 3 { return Err(vc_i18n::t!("emu-m65eth-prg-zu-kurz").to_string()); }
        let adr = u16::from_le_bytes([prg[0], prg[1]]);
        self.schreiben(adr as u32, &prg[2..])?;
        Ok(adr)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn weckpaket_hat_kennung_und_code() {
        let p = weckpaket(TASTENCODE_LADEN);
        assert_eq!(p.len(), 128);
        assert_eq!(&p[0x24..0x2E], &[0x65, b'G', b'S', b'K', b'E', b'Y', b'C', b'O', b'D', b'E']);
        assert_eq!(&p[0x2E..0x30], &[0x00, 0x80]);
        assert!(p[..0x24].iter().all(|b| *b == 0));
    }
    #[test] fn anfrage_und_antwort() {
        let mut a = anfrage(op::LESEN, &[1, 2, 3]);
        folge_setzen(&mut a, 0x0102);
        assert_eq!(a, b"mreq\x02\x01\x04\x01\x02\x03");
        assert_eq!(folge_von(&a), Some(0x0102));
        let mut r = a.clone(); r[..4].copy_from_slice(b"mrsp");
        assert!(ist_antwort(&r, op::LESEN) && !ist_antwort(&r, op::SCHREIBEN) && !ist_antwort(&a, op::LESEN) && !ist_antwort(&r[..5], op::LESEN));
    }
    #[test] fn suche_findet_meldung_auf_dem_eigenen_rechner() {
        // Attrappe: sendet `mega65` an die Schleife des eigenen Rechners (kein Multicast nötig)
        let Ok(empf) = UdpSocket::bind("[::1]:0") else { return };   // ohne IPv6 auf diesem Rechner nichts zu prüfen
        let ziel = empf.local_addr().unwrap();
        let t = std::thread::spawn(move || { let s = UdpSocket::bind("[::1]:0").unwrap(); for _ in 0..20 { let _ = s.send_to(b"mega65", ziel); std::thread::sleep(Duration::from_millis(50)); } });
        let von = suchen_auf(&empf, Duration::from_secs(3), None).unwrap();
        assert!(von.ip().is_loopback());
        let _ = t.join();
    }
    #[test] fn suche_ohne_geraet_meldet_zeitueberschreitung() {
        let Ok(empf) = UdpSocket::bind("[::1]:0") else { return };
        assert!(suchen_auf(&empf, Duration::from_millis(300), None).unwrap_err().contains("Shift"));
    }

    /// Attrappe des Geräteprogramms: antwortet mit dem Echo der Nutzdaten; lässt jedes n-te Paket verschwinden und doppelt jedes m-te
    struct Attrappe { aus: std::collections::VecDeque<Vec<u8>>, gesendet: usize, verliere_jedes: usize, doppel_jedes: usize, tot: bool }
    impl Strecke for Attrappe {
        fn senden(&mut self, p: &[u8]) -> std::io::Result<()> {
            self.gesendet += 1;
            if self.tot || (self.verliere_jedes > 0 && self.gesendet % self.verliere_jedes == 0) { return Ok(()); }
            let mut r = p.to_vec(); r[..4].copy_from_slice(b"mrsp");
            self.aus.push_back(r.clone());
            if self.doppel_jedes > 0 && self.gesendet % self.doppel_jedes == 0 { self.aus.push_back(r); }
            Ok(())
        }
        fn empfangen(&mut self, frist: Duration) -> std::io::Result<Option<Vec<u8>>> {
            match self.aus.pop_front() { Some(p) => Ok(Some(p)), None => { std::thread::sleep(frist.min(Duration::from_millis(2))); Ok(None) } }
        }
    }
    fn sitzung(verliere: usize, doppel: usize, tot: bool) -> Sitzung<Attrappe> {
        let mut s = Sitzung::neu(Attrappe { aus: Default::default(), gesendet: 0, verliere_jedes: verliere, doppel_jedes: doppel, tot });
        s.zeiten = Zeiten { frist: Duration::from_millis(5), versuche: 4, fenster: 3 };
        s
    }
    #[test] fn sitzung_einzelne_anfrage() {
        let mut s = sitzung(0, 0, false);
        assert_eq!(s.anfragen(op::LESEN, &[9, 8, 7]).unwrap(), vec![9, 8, 7]);
    }
    #[test] fn sitzung_wiederholt_bei_verlust_und_ignoriert_doppelte() {
        let mut s = sitzung(3, 2, false);
        let a: Vec<(u8, Vec<u8>)> = (0..20u8).map(|i| (op::SCHREIBEN, vec![i, i + 1])).collect();
        let r = s.fenster(&a).unwrap();
        assert_eq!(r.len(), 20);
        for (i, x) in r.iter().enumerate() { assert_eq!(x, &vec![i as u8, i as u8 + 1], "Antwort {i} gehoert zur Anfrage {i}"); }
    }
    #[test] fn sitzung_meldet_nach_den_versuchen_keine_antwort() {
        let mut s = sitzung(0, 0, true);
        let e = s.anfragen(op::HALLO, &[]).unwrap_err();
        assert!(e.contains("antwortet nicht") || e.contains("not answering"), "{e}");
        assert_eq!(s.strecke().gesendet, 4);
    }
    #[test] fn sitzung_nimmt_nur_antworten_zur_richtigen_operation() {
        let mut s = sitzung(0, 0, false);
        // eine Fremdantwort (andere Operation, gleiche Folgenummer) darf die offene Anfrage nicht abschliessen
        let mut falsch = anfrage(op::LESEN, &[1]); folge_setzen(&mut falsch, 1); falsch[..4].copy_from_slice(b"mrsp");
        s.strecke().aus.push_back(falsch);
        assert_eq!(s.anfragen(op::SCHREIBEN, &[5]).unwrap(), vec![5]);
    }

    /// Attrappe des Geräts: führt die Ethlet-Pakete nach ihrer Kennung aus (Speicher schreiben, Springen) und schickt das Paket als Echo zurück
    struct Geraet { aus: std::collections::VecDeque<Vec<u8>>, speicher: std::collections::HashMap<u32, u8>, sprung: Option<u16>, gesendet: usize, verliere_jedes: usize, verfaelsche: bool }
    impl Geraet { fn neu(verliere: usize) -> Geraet { Geraet { aus: Default::default(), speicher: Default::default(), sprung: None, gesendet: 0, verliere_jedes: verliere, verfaelsche: false } } }
    impl Strecke for Geraet {
        fn senden(&mut self, p: &[u8]) -> std::io::Result<()> {
            self.gesendet += 1;
            if self.verliere_jedes > 0 && self.gesendet % self.verliere_jedes == 0 { return Ok(()); }
            assert_eq!(p.len(), ethlet::NUTZTEIL); assert_eq!(p[0], 0xA9, "ETHLOAD fuehrt nur Pakete aus, die mit LDA # beginnen");
            match p[1] {
                ethlet::KENNUNG_SCHREIBEN => {
                    let mb = p[ethlet::SCHREIBEN_ZIEL_MB] as u32;
                    let n = u16::from_le_bytes([p[ethlet::SCHREIBEN_ANZAHL], p[ethlet::SCHREIBEN_ANZAHL + 1]]) as usize;
                    let adr = u16::from_le_bytes([p[ethlet::SCHREIBEN_ZIEL_ADR], p[ethlet::SCHREIBEN_ZIEL_ADR + 1]]) as u32;
                    let bank = (p[ethlet::SCHREIBEN_ZIEL_BANK] & 0x0F) as u32;
                    let basis = (mb << 20) | (bank << 16) | adr;
                    for i in 0..n { self.speicher.insert(basis + i as u32, p[ethlet::DATEN + i]); }
                }
                ethlet::KENNUNG_SPRINGEN => self.sprung = Some(u16::from_le_bytes([p[ethlet::SPRINGEN_ZIEL], p[ethlet::SPRINGEN_ZIEL + 1]])),
                _ => {}
            }
            let mut echo = p.to_vec();
            if self.verfaelsche { echo[ethlet::DATEN + 5] ^= 0xFF; }
            self.aus.push_back(echo);
            Ok(())
        }
        fn empfangen(&mut self, frist: Duration) -> std::io::Result<Option<Vec<u8>>> {
            match self.aus.pop_front() { Some(p) => Ok(Some(p)), None => { std::thread::sleep(frist.min(Duration::from_millis(2))); Ok(None) } }
        }
    }
    fn lader(verliere: usize) -> Lader<Geraet> {
        let mut l = Lader::neu(Geraet::neu(verliere));
        l.sitzung.zeiten = Zeiten { frist: Duration::from_millis(5), versuche: 6, fenster: 4 };
        l
    }
    #[test] fn lader_ping_und_springen() {
        let mut l = lader(0);
        l.anpingen().unwrap();
        l.springen(0x2010).unwrap();
        assert_eq!(l.sitzung.strecke().sprung, Some(0x2010));
    }
    #[test] fn lader_schreibt_prg_an_die_ladeadresse_auch_bei_verlust() {
        let mut l = lader(4);
        let inhalt: Vec<u8> = (0..5000u32).map(|i| (i % 251) as u8).collect();
        let mut prg = vec![0x01, 0x20]; prg.extend_from_slice(&inhalt);
        assert_eq!(l.prg_laden(&prg).unwrap(), 0x2001);
        let g = l.sitzung.strecke();
        for (i, b) in inhalt.iter().enumerate() { assert_eq!(g.speicher.get(&(0x2001 + i as u32)), Some(b), "Byte {i}"); }
        assert_eq!(g.speicher.len(), inhalt.len(), "nichts ausserhalb des Programms geschrieben");
    }
    #[test] fn lader_teilt_an_der_megabytegrenze() {
        let mut l = lader(0);
        let daten = vec![0xAB; 300];
        l.schreiben(0x0F_FF00 + 100, &daten).unwrap();   // 156 Byte unter der Grenze, Rest ueber der Grenze
        let g = l.sitzung.strecke();
        assert_eq!(g.speicher.len(), 300);
        assert_eq!(g.speicher.get(&0x0F_FFFF), Some(&0xAB)); assert_eq!(g.speicher.get(&0x10_0000), Some(&0xAB));
        assert_eq!(g.gesendet, 2, "zwei Pakete: eines je Megabyte");
    }
    #[test] fn lader_meldet_abweichendes_echo() {
        let mut l = lader(0); l.sitzung.strecke().verfaelsche = true;
        assert!(l.schreiben(0x2001, &[1, 2, 3, 4, 5, 6, 7, 8]).is_err());
    }
    #[test] fn ethlet_pakete_haben_die_richtige_form() {
        assert!(ethlet::schreiben(0x2001, &[]).is_err());
        assert!(ethlet::schreiben(0x0F_FFFF, &[1, 2]).is_err(), "ueber die Megabytegrenze");
        assert!(ethlet::schreiben(0x1000_0000, &[1]).is_err(), "mehr als 28 Bit");
        let p = ethlet::schreiben(0x0123_4567, &[9]).unwrap();
        assert_eq!(p.len(), 1280); assert_eq!(&p[..2], &[0xA9, 0x02]);
        assert_eq!((p[ethlet::SCHREIBEN_ZIEL_MB], p[ethlet::SCHREIBEN_ZIEL_BANK]), (0x12, 0x03));
        assert_eq!(&p[ethlet::SCHREIBEN_ZIEL_ADR..ethlet::SCHREIBEN_ZIEL_ADR + 2], &[0x67, 0x45]);
        assert_eq!(p[ethlet::DATEN], 9);
    }

    #[test] fn sys_ziel_aus_der_basiczeile() {
        // $2001: Zeiger, Zeilennummer 10, SYS (Token $9E) "8210"
        let prg = [0x01, 0x20, 0x0B, 0x20, 0x0A, 0x00, 0x9E, b'8', b'2', b'1', b'0', 0x00, 0x00, 0x00];
        assert_eq!(sys_ziel(&prg), Some(8210));
        let mit_leerzeichen = [0x01, 0x20, 0x0C, 0x20, 0x0A, 0x00, 0x9E, b' ', b'4', b'0', b'9', b'6', 0x00, 0x00, 0x00];
        assert_eq!(sys_ziel(&mit_leerzeichen), Some(4096));
        assert_eq!(sys_ziel(&[0x00, 0xC0, 0xA9, 0x00, 0x60]), None);
        assert_eq!(sys_ziel(&[0x01]), None);
    }
    #[test] fn schnittstelle_aus_zahl_und_leer() {
        assert_eq!(schnittstelle_nummer("7"), Some(7));
        assert_eq!(schnittstelle_nummer("  "), None);
        assert_eq!(schnittstelle_nummer("gibt-es-nicht-0"), None);
    }
    #[test] fn basicstart_traegt_ende_und_run_ein() {
        let p = ethlet::basicstart(0x20E8, true);
        assert_eq!(p.len(), ethlet::NUTZTEIL);
        assert_eq!(&p[ethlet::BASICSTART_ENDE..ethlet::BASICSTART_ENDE + 3], [0xE8, 0x20, 1]);
        assert_eq!(&p[..2], [0xA9, ethlet::KENNUNG_BASICSTART]);
        assert_eq!(ethlet::basicstart(0x20E8, false)[ethlet::BASICSTART_RUN], 0);
    }
}
