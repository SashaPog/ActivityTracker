//! Process exe lookup via `OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION)`,
//! token elevation (SPEC §2.2.1) and the exe's FileDescription.

use std::ffi::c_void;
use std::iter::once;

use windows::Win32::Foundation::{CloseHandle, E_ACCESSDENIED, FILETIME, HANDLE};
use windows::Win32::Security::{GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation};
use windows::Win32::Storage::FileSystem::{
    GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW,
};
use windows::Win32::System::Threading::{
    GetCurrentProcess, GetProcessTimes, OpenProcess, OpenProcessToken, PROCESS_NAME_WIN32,
    PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows::core::{PCWSTR, PWSTR, w};

use crate::platform::process_cache::{OpenError, ProcessCache, ProcessProbe, clean_description};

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

    fn description(&mut self, image_path: &str) -> Option<String> {
        file_description(image_path)
    }
}

/// NUL-terminated UTF-16 for Win32 string parameters.
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(once(0)).collect()
}

/// Language/code-page pairs tried after the file's own: US English with
/// Unicode or Western code pages, and neutral.
const FALLBACK_TRANSLATIONS: [(u16, u16); 3] = [(0x0409, 0x04B0), (0x0409, 0x04E4), (0, 0x04B0)];

/// The FileDescription of the exe at `path` ("Google Chrome"), from its
/// version resource. Runs once per new process (cache miss), not per tick.
pub fn file_description(path: &str) -> Option<String> {
    let path = wide(path);
    let name = PCWSTR(path.as_ptr());
    // SAFETY: `name` is NUL-terminated and outlives the call.
    let size = unsafe { GetFileVersionInfoSizeW(name, None) };
    if size == 0 {
        return None;
    }
    let mut data = vec![0u8; usize::try_from(size).ok()?];
    // SAFETY: `data` holds `size` writable bytes; `name` as above.
    unsafe { GetFileVersionInfoW(name, None, size, data.as_mut_ptr().cast()) }.ok()?;
    let block: *const c_void = data.as_ptr().cast();

    let mut translations = Vec::new();
    let mut ptr: *mut c_void = std::ptr::null_mut();
    let mut len: u32 = 0;
    // SAFETY: `block` is the version block filled above; the out pointers
    // are valid. On success `ptr` points into `data`, which outlives its use.
    if unsafe {
        VerQueryValueW(
            block,
            w!("\\VarFileInfo\\Translation"),
            &raw mut ptr,
            &raw mut len,
        )
    }
    .as_bool()
        && !ptr.is_null()
    {
        let pairs = usize::try_from(len).ok()? / 4;
        // SAFETY: the Translation value is `len` bytes of (language,
        // code page) u16 pairs inside `data`, suitably aligned by the API.
        let units = unsafe { std::slice::from_raw_parts(ptr.cast::<u16>(), pairs * 2) };
        translations.extend(units.as_chunks().0.iter().map(|&[lang, page]| (lang, page)));
    }
    translations.extend(FALLBACK_TRANSLATIONS);

    for (lang, code_page) in translations {
        let key = wide(&format!(
            "\\StringFileInfo\\{lang:04x}{code_page:04x}\\FileDescription"
        ));
        let mut ptr: *mut c_void = std::ptr::null_mut();
        let mut len: u32 = 0;
        // SAFETY: as above; `key` is NUL-terminated and outlives the call.
        let found =
            unsafe { VerQueryValueW(block, PCWSTR(key.as_ptr()), &raw mut ptr, &raw mut len) }
                .as_bool();
        if !found || ptr.is_null() || len == 0 {
            continue;
        }
        // SAFETY: a string value is `len` UTF-16 units (with its NUL)
        // inside `data`.
        let units =
            unsafe { std::slice::from_raw_parts(ptr.cast::<u16>(), usize::try_from(len).ok()?) };
        if let Some(d) = clean_description(&String::from_utf16_lossy(units)) {
            return Some(d);
        }
    }
    None
}

fn filetime_to_u64(ft: FILETIME) -> u64 {
    (u64::from(ft.dwHighDateTime) << 32) | u64::from(ft.dwLowDateTime)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_file_description_of_a_system_exe() {
        let windir = std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".into());
        let d = file_description(&format!(r"{windir}\explorer.exe"));
        assert!(d.is_some_and(|d| !d.is_empty()), "explorer.exe has one");
        assert_eq!(file_description(r"C:\definitely\missing.exe"), None);
    }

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
