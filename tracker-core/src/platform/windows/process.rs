//! Process exe lookup via `OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION)`,
//! and token elevation (SPEC §2.2.1).

use std::ffi::c_void;

use windows::Win32::Foundation::{CloseHandle, E_ACCESSDENIED, FILETIME, HANDLE};
use windows::Win32::Security::{GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation};
use windows::Win32::System::Threading::{
    GetCurrentProcess, GetProcessTimes, OpenProcess, OpenProcessToken, PROCESS_NAME_WIN32,
    PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows::core::PWSTR;

use crate::platform::process_cache::{OpenError, ProcessCache, ProcessProbe};

/// Image path buffer, in UTF-16 units. Long enough for `\\?\` paths in practice.
const PATH_BUF_LEN: usize = 1024;

/// The real [`ProcessCache`].
pub type ProcessResolver = ProcessCache<Win32Probe>;

impl ProcessResolver {
    /// A resolver backed by Win32 with the default capacity.
    pub fn win32() -> Self {
        ProcessCache::new(Win32Probe::default())
    }
}

/// Whether this process runs elevated; `false` if its token cannot be read.
pub fn current_process_elevated() -> bool {
    // SAFETY: returns a pseudo-handle that needs no closing.
    let process = unsafe { GetCurrentProcess() };
    token_elevated(process).unwrap_or(false)
}

/// Token elevation of the process behind `process`; `None` if the token
/// cannot be opened or queried.
fn token_elevated(process: HANDLE) -> Option<bool> {
    let mut token = HANDLE::default();
    // SAFETY: `process` is an open process handle (or the current-process
    // pseudo-handle); `token` is a valid out-pointer for the call.
    unsafe { OpenProcessToken(process, TOKEN_QUERY, &mut token) }.ok()?;
    let token = OwnedProcess(token); // any kernel handle; closed on drop
    let mut info = TOKEN_ELEVATION::default();
    let mut len = 0u32;
    let size = u32::try_from(size_of::<TOKEN_ELEVATION>()).ok()?;
    // SAFETY: the token is open with TOKEN_QUERY; `info` is a valid buffer of
    // exactly `size` bytes and `len` a valid out-pointer.
    unsafe {
        GetTokenInformation(
            token.0,
            TokenElevation,
            Some((&raw mut info).cast::<c_void>()),
            size,
            &mut len,
        )
    }
    .ok()?;
    Some(info.TokenIsElevated != 0)
}

/// A process (or token) handle closed on drop.
pub struct OwnedProcess(HANDLE);

impl Drop for OwnedProcess {
    fn drop(&mut self) {
        // SAFETY: the handle came from a successful `OpenProcess`, is owned by
        // this value only, and is closed exactly once here.
        let _ = unsafe { CloseHandle(self.0) };
    }
}

/// Win32 implementation of [`ProcessProbe`]. Reuses one path buffer.
pub struct Win32Probe {
    buf: Vec<u16>,
}

impl Default for Win32Probe {
    fn default() -> Self {
        Self {
            buf: vec![0; PATH_BUF_LEN],
        }
    }
}

impl ProcessProbe for Win32Probe {
    type Handle = OwnedProcess;

    fn open(&mut self, pid: u32) -> Result<OwnedProcess, OpenError> {
        if pid == 0 {
            return Err(OpenError::Gone);
        }
        // SAFETY: plain FFI call with no pointers; the returned handle is
        // wrapped in `OwnedProcess`, which closes it.
        match unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) } {
            Ok(h) => Ok(OwnedProcess(h)),
            Err(e) if e.code() == E_ACCESSDENIED => Err(OpenError::Denied),
            Err(_) => Err(OpenError::Gone),
        }
    }

    fn creation_time(&mut self, handle: &OwnedProcess) -> Option<u64> {
        let mut created = FILETIME::default();
        let mut exited = FILETIME::default();
        let mut kernel = FILETIME::default();
        let mut user = FILETIME::default();
        // SAFETY: the handle is open; all four out-pointers are valid local
        // FILETIMEs that outlive the call.
        unsafe { GetProcessTimes(handle.0, &mut created, &mut exited, &mut kernel, &mut user) }
            .ok()?;
        Some(filetime_to_u64(created))
    }

    fn image_path(&mut self, handle: &OwnedProcess) -> Option<String> {
        let mut len = u32::try_from(self.buf.len()).ok()?;
        // SAFETY: the handle is open; `buf` holds `len` writable u16s, and the
        // call writes at most `len` units and stores the written count in `len`.
        unsafe {
            QueryFullProcessImageNameW(
                handle.0,
                PROCESS_NAME_WIN32,
                PWSTR(self.buf.as_mut_ptr()),
                &mut len,
            )
        }
        .ok()?;
        let written = self.buf.get(..usize::try_from(len).ok()?)?;
        Some(String::from_utf16_lossy(written))
    }

    fn is_elevated(&mut self, handle: &OwnedProcess) -> Option<bool> {
        token_elevated(handle.0)
    }
}

fn filetime_to_u64(ft: FILETIME) -> u64 {
    (u64::from(ft.dwHighDateTime) << 32) | u64::from(ft.dwLowDateTime)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filetime_combines_high_and_low() {
        let ft = FILETIME {
            dwLowDateTime: 0x0000_0002,
            dwHighDateTime: 0x0000_0001,
        };
        assert_eq!(filetime_to_u64(ft), 0x1_0000_0002);
    }

    #[test]
    fn resolves_own_process() {
        let mut r = ProcessResolver::win32();
        let info = r.get(std::process::id()).expect("own process").clone();
        assert!(info.exe_name.ends_with(".exe"), "{}", info.exe_name);
        assert_eq!(info.exe_name, info.exe_name.to_lowercase());
        assert!(!info.exe_path.is_empty());
        assert_eq!(r.len(), 1);
    }

    #[test]
    fn own_elevation_matches_the_cache() {
        let mut r = ProcessResolver::win32();
        let info = r.get(std::process::id()).expect("own process");
        assert_eq!(info.elevated, current_process_elevated());
    }

    #[test]
    fn pid_zero_is_gone() {
        let mut r = ProcessResolver::win32();
        assert_eq!(r.get(0), None);
    }
}
