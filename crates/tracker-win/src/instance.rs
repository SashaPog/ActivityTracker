//! Whether an app flavour is running, by its single-instance mutex
//! (`tauri-plugin-single-instance` names it `<identifier>-sim`).

use std::iter::once;

use windows::Win32::Foundation::CloseHandle;
use windows::Win32::System::Threading::{OpenMutexW, SYNCHRONIZATION_SYNCHRONIZE};
use windows::core::PCWSTR;

/// True if an app with Tauri `identifier` runs in this session.
pub fn instance_running(identifier: &str) -> bool {
    let name: Vec<u16> = format!("{identifier}-sim")
        .encode_utf16()
        .chain(once(0))
        .collect();
    // SAFETY: `name` is NUL-terminated and outlives the call.
    match unsafe { OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, false, PCWSTR(name.as_ptr())) } {
        Ok(handle) => {
            // SAFETY: `handle` was just opened and is closed once.
            let _ = unsafe { CloseHandle(handle) };
            true
        }
        Err(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_made_up_identifier_is_not_running() {
        assert!(!instance_running("com.activitytracker.test.not-running"));
    }
}
