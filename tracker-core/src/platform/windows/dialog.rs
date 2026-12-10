//! A blocking error message box, for failures before any window exists
//! (refused start, failed backup; SPEC §0, §10.1).

use std::iter::once;

use windows::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW};
use windows::core::PCWSTR;

/// Shows `text` with `caption` and waits for OK.
pub fn error_box(caption: &str, text: &str) {
    let caption: Vec<u16> = caption.encode_utf16().chain(once(0)).collect();
    let text: Vec<u16> = text.encode_utf16().chain(once(0)).collect();
    // SAFETY: both strings are NUL-terminated and outlive the call; no owner
    // window.
    unsafe {
        MessageBoxW(
            None,
            PCWSTR(text.as_ptr()),
            PCWSTR(caption.as_ptr()),
            MB_OK | MB_ICONERROR,
        );
    }
}
