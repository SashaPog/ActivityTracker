//! Blocking message boxes: for failures before any window exists (refused
//! start, failed backup; SPEC §0, §10.1) and for the tray (§6.6).

use std::iter::once;

use windows::Win32::UI::WindowsAndMessaging::{
    IDNO, IDYES, MB_DEFBUTTON3, MB_ICONERROR, MB_ICONINFORMATION, MB_ICONQUESTION, MB_OK,
    MB_SETFOREGROUND, MB_TOPMOST, MB_YESNOCANCEL, MESSAGEBOX_RESULT, MESSAGEBOX_STYLE, MessageBoxW,
};
use windows::core::PCWSTR;

fn message_box(caption: &str, text: &str, style: MESSAGEBOX_STYLE) -> MESSAGEBOX_RESULT {
    let caption: Vec<u16> = caption.encode_utf16().chain(once(0)).collect();
    let text: Vec<u16> = text.encode_utf16().chain(once(0)).collect();
    // SAFETY: both strings are NUL-terminated and outlive the call; no owner
    // window.
    unsafe { MessageBoxW(None, PCWSTR(text.as_ptr()), PCWSTR(caption.as_ptr()), style) }
}

/// Shows `text` with `caption` and waits for OK.
pub fn error_box(caption: &str, text: &str) {
    message_box(caption, text, MB_OK | MB_ICONERROR);
}

/// [`error_box`] for what is no error, in front of other windows.
pub fn info_box(caption: &str, text: &str) {
    let style = MB_OK | MB_ICONINFORMATION | MB_SETFOREGROUND | MB_TOPMOST;
    message_box(caption, text, style);
}

/// The answer to [`ask_box`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Choice {
    Yes,
    No,
    Cancel,
}

/// Asks yes, no or cancel in front of other windows; "Cancel" has the focus.
pub fn ask_box(caption: &str, text: &str) -> Choice {
    let style = MB_YESNOCANCEL | MB_ICONQUESTION | MB_DEFBUTTON3 | MB_SETFOREGROUND | MB_TOPMOST;
    match message_box(caption, text, style) {
        IDYES => Choice::Yes,
        IDNO => Choice::No,
        _ => Choice::Cancel,
    }
}
