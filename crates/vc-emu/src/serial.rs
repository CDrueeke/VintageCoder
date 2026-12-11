// SPDX-License-Identifier: GPL-3.0-or-later
//! Serielle Schnittstelle für den MEGA65-Monitor: 8N1 ohne Flusskontrolle. Lesen kehrt nach etwa 0,3 s ohne Daten mit `Ok(0)` zurück.
//! macOS/Linux stellen die Schnittstelle über `stty` ein, Windows über die Win32-Aufrufe (`CreateFileW`, `SetCommState`, `SetCommTimeouts`).
use std::io::{ErrorKind, Read, Write};

/// Byte-Strom zum Monitor (Hardware oder Attrappe im Test)
pub(crate) trait Port: Read + Write + Send {
    /// Noch nicht abgeholte Eingabe verwerfen
    fn discard_input(&mut self) {}
}

/// Warum sich die Schnittstelle nicht öffnen ließ
#[derive(Debug)]
pub(crate) enum OpenError { Missing, Busy, Denied, Configure, Other(String) }

fn classify(e: &std::io::Error) -> OpenError {
    // Windows meldet einen belegten Port mit „Zugriff verweigert“ (5); Unix kennt dafür EBUSY (16)
    if e.kind() == ErrorKind::NotFound { OpenError::Missing }
    else if cfg!(windows) && e.raw_os_error() == Some(5) || cfg!(unix) && e.raw_os_error() == Some(16) { OpenError::Busy }
    else if e.kind() == ErrorKind::PermissionDenied { OpenError::Denied }
    else { OpenError::Other(e.to_string()) }
}

/// `COM5`, `com5:` und `\\.\COM5` → Gerätepfad `\\.\COM5` (die lange Form gilt auch ab COM10)
#[cfg_attr(not(windows), allow(dead_code))]
fn windows_path(dev: &str) -> String {
    let d = dev.trim().trim_end_matches(':');
    let d = d.strip_prefix(r"\\.\").unwrap_or(d);
    format!(r"\\.\{}", d.to_ascii_uppercase())
}

#[cfg(not(windows))]
mod imp {
    use super::*;
    use std::process::{Command, Stdio};

    impl Port for std::fs::File {}

    pub(crate) fn open(dev: &str, baud: u32) -> Result<Box<dyn Port>, OpenError> {
        if !std::path::Path::new(dev).exists() { return Err(OpenError::Missing); }
        let open = || std::fs::OpenOptions::new().read(true).write(true).open(dev).map_err(|e| classify(&e));
        // macOS: tcsetattr lehnt Raten über 921600 ab (zum Beispiel die 2000000 des MEGA65); dort stellt stty eine Standardrate ein und IOSSIOSPEED setzt danach die gewünschte
        let stty_rate = if cfg!(target_os = "macos") && baud > 921_600 { 115_200 } else { baud };
        // Schnittstelle: roh, 8N1, kein Echo; Lesen kehrt nach 0,3 s ohne Daten zurück (VMIN=0, VTIME=3)
        let ok = Command::new("stty").args([if cfg!(target_os = "linux") { "-F" } else { "-f" }, dev, &stty_rate.to_string(), "raw", "-echo", "cs8", "-cstopb", "-parenb", "min", "0", "time", "3"])
            .stdout(Stdio::null()).stderr(Stdio::null()).status().map_err(|e| OpenError::Other(format!("stty: {e}")))?;
        if !ok.success() { open()?; return Err(OpenError::Configure); }
        let f = open()?;
        #[cfg(target_os = "macos")]
        if stty_rate != baud {
            use std::os::fd::AsRawFd;
            // IOSSIOSPEED = _IOW('T', 2, speed_t) mit speed_t = unsigned long (8 Byte)
            const IOSSIOSPEED: libc::c_ulong = 0x8008_5402;
            let speed: libc::c_ulong = baud as libc::c_ulong;
            // SAFETY: gültiger, offener Dateideskriptor; `speed` lebt über den Aufruf
            if unsafe { libc::ioctl(f.as_raw_fd(), IOSSIOSPEED, &speed) } != 0 { return Err(OpenError::Configure); }
        }
        Ok(Box::new(f))
    }
}

#[cfg(windows)]
mod imp {
    use super::*;
    use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
    use windows_sys::Win32::Devices::Communication::{GetCommState, PurgeComm, SetCommState, SetCommTimeouts, SetupComm, COMMTIMEOUTS, DCB, NOPARITY, ONESTOPBIT, PURGE_RXCLEAR};
    use windows_sys::Win32::Foundation::{GENERIC_READ, GENERIC_WRITE, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::Storage::FileSystem::{CreateFileW, ReadFile, WriteFile, OPEN_EXISTING};

    /// DCB-Bitfeld: fBinary, DTR ein, RTS ein, keine Flusskontrolle
    const FLAGS: u32 = 1 | (1 << 4) | (1 << 12);

    struct Com(OwnedHandle);

    impl Read for Com {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            let mut n = 0u32;
            // SAFETY: gültiges, offenes Handle; Puffer und Länge gehören zusammen
            let ok = unsafe { ReadFile(self.0.as_raw_handle() as _, buf.as_mut_ptr(), buf.len().min(1 << 16) as u32, &mut n, std::ptr::null_mut()) };
            if ok == 0 { Err(std::io::Error::last_os_error()) } else { Ok(n as usize) }
        }
    }
    impl Write for Com {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            let mut n = 0u32;
            // SAFETY: wie beim Lesen
            let ok = unsafe { WriteFile(self.0.as_raw_handle() as _, buf.as_ptr(), buf.len().min(1 << 16) as u32, &mut n, std::ptr::null_mut()) };
            if ok == 0 { Err(std::io::Error::last_os_error()) } else if n == 0 && !buf.is_empty() { Err(ErrorKind::TimedOut.into()) } else { Ok(n as usize) }
        }
        fn flush(&mut self) -> std::io::Result<()> { Ok(()) }
    }
    impl Port for Com {
        // SAFETY: gültiges, offenes Handle
        fn discard_input(&mut self) { unsafe { PurgeComm(self.0.as_raw_handle() as _, PURGE_RXCLEAR); } }
    }

    pub(crate) fn open(dev: &str, baud: u32) -> Result<Box<dyn Port>, OpenError> {
        let path: Vec<u16> = windows_path(dev).encode_utf16().chain([0]).collect();
        // SAFETY: `path` ist nullterminiert; ohne Freigabe (der Port ist exklusiv)
        let h = unsafe { CreateFileW(path.as_ptr(), GENERIC_READ | GENERIC_WRITE, 0, std::ptr::null(), OPEN_EXISTING, 0, std::ptr::null_mut()) };
        if h == INVALID_HANDLE_VALUE { return Err(classify(&std::io::Error::last_os_error())); }
        // SAFETY: `h` ist ein frisch geöffnetes Handle ohne anderen Besitzer
        let com = Com(unsafe { OwnedHandle::from_raw_handle(h as _) });
        // SAFETY: DCB und COMMTIMEOUTS sind reine Datenstrukturen; Null ist ein gültiger Ausgangswert
        unsafe {
            let mut dcb: DCB = std::mem::zeroed();
            dcb.DCBlength = std::mem::size_of::<DCB>() as u32;
            if GetCommState(h, &mut dcb) == 0 { return Err(OpenError::Configure); }
            dcb.BaudRate = baud; dcb.ByteSize = 8; dcb.Parity = NOPARITY; dcb.StopBits = ONESTOPBIT; dcb._bitfield = FLAGS;
            // sofort zurück, sobald Daten da sind, sonst nach 300 ms ohne Daten; Schreiben höchstens 2 s + 1 ms je Byte
            let t = COMMTIMEOUTS { ReadIntervalTimeout: u32::MAX, ReadTotalTimeoutMultiplier: u32::MAX, ReadTotalTimeoutConstant: 300, WriteTotalTimeoutMultiplier: 1, WriteTotalTimeoutConstant: 2000 };
            if SetCommState(h, &dcb) == 0 || SetCommTimeouts(h, &t) == 0 || SetupComm(h, 1 << 16, 1 << 16) == 0 { return Err(OpenError::Configure); }
            PurgeComm(h, PURGE_RXCLEAR);
        }
        Ok(Box::new(com))
    }
}

pub(crate) use imp::open;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_geraetepfad() {
        for d in ["COM5", "com5", "COM5:", r"\\.\COM5", " COM5 "] { assert_eq!(windows_path(d), r"\\.\COM5", "{d}"); }
        assert_eq!(windows_path("COM12"), r"\\.\COM12");
    }

    #[test]
    fn fehlende_schnittstelle() {
        assert!(matches!(open(if cfg!(windows) { "COM250" } else { "/dev/gibt-es-nicht" }, 2_000_000), Err(OpenError::Missing)));
    }
}
