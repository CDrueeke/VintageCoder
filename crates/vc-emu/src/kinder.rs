// SPDX-License-Identifier: GPL-3.0-or-later
//! Die Emulatorprozesse der Adapter enden mit der Anwendung, auf jedem Weg: Beenden, Absturz, Abschießen (dev#132). Auf `Drop` ist dafür kein Verlass, weil beim Ende der
//! Anwendung (`std::process::exit`) und beim Absturz kein Destruktor läuft. Deshalb übernimmt das Betriebssystem:
//! Unter Windows hängt jeder Emulator an einem Job-Objekt, das beim Schließen seines letzten Handles (Prozessende) alles darin beendet.
//! Unter macOS und Linux wartet je Emulator eine kleine Wache (`/bin/sh`) an einer Leitung, die mit dem Ende der Anwendung zugeht.
//! Betroffen sind nur Prozesse, die VintageCoder selbst gestartet hat (Prozessnummer bzw. die eigene Kennung des Starts).
use std::process::Child;

/// Gehört zum gestarteten Prozess; wird sie fallen gelassen (Emulator beendet oder an einen anderen Verwalter übergeben), ist die Wache aufgehoben (nur Unix).
pub struct Wache(#[cfg(unix)] Option<Child>);

/// `marker`: Kennung in der Kommandozeile für Prozesse, die der gestartete selbst startet (VICE unter macOS ist ein Skript); leer: keine
#[cfg(unix)]
pub(crate) fn bewachen(child: &Child, marker: &str) -> Wache { wache(child, marker, false) }

/// Wie [`bewachen`] für den mit „Starten“ geöffneten Emulator: Unter macOS und Linux endet die ganze Prozessgruppe, die der gestartete Prozess anführt
/// (Kette von Startskripten); unter Windows erfasst das Job-Objekt die Nachkommen ohnehin.
#[cfg(unix)]
pub fn bewachen_gruppe(child: &Child) -> Wache { wache(child, "", true) }
#[cfg(not(unix))]
pub fn bewachen_gruppe(child: &Child) -> Wache { bewachen(child, "") }

#[cfg(unix)]
fn wache(child: &Child, marker: &str, gruppe: bool) -> Wache {
    use std::os::unix::process::CommandExt;
    use std::process::{Command, Stdio};
    // `read` kehrt erst zurück, wenn die Leitung zugeht: beim Ende dieses Prozesses
    const SKRIPT: &str = r#"read x; kill -9 "$1" 2>/dev/null; if [ -n "$3" ]; then kill -s KILL -- "-$1" 2>/dev/null; fi; if [ -n "$2" ]; then pkill -KILL -f "$2"; fi"#;
    Wache(Command::new("/bin/sh").args(["-c", SKRIPT, "vc-wache", &child.id().to_string(), marker, if gruppe { "gruppe" } else { "" }]).stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null())
        .process_group(0).spawn().ok())       // eigene Gruppe: ein Signal an die Gruppe der Anwendung trifft die Wache nicht
}

#[cfg(unix)]
impl Drop for Wache {
    fn drop(&mut self) { if let Some(mut w) = self.0.take() { let _ = w.kill(); let _ = w.wait(); } }     // erst beenden: ein bloßes Schließen der Leitung löste sie aus
}

#[cfg(windows)]
pub(crate) fn bewachen(child: &Child, _marker: &str) -> Wache {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::System::JobObjects::{AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation, SetInformationJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE};
    static JOB: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    let job = *JOB.get_or_init(|| unsafe {
        let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());       // nicht vererbbar: nur diese Anwendung hält das Handle
        if job.is_null() { return 0; }
        let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
        info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        SetInformationJobObject(job, JobObjectExtendedLimitInformation, (&raw const info).cast(), std::mem::size_of_val(&info) as u32);
        job as usize
    });
    if job != 0 { unsafe { AssignProcessToJobObject(job as _, child.as_raw_handle() as _); } }
    Wache()
}

#[cfg(not(any(unix, windows)))]
pub(crate) fn bewachen(_child: &Child, _marker: &str) -> Wache { Wache() }
