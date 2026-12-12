//! OS-facing signal sources (SPEC §2.2).
//!
//! Win32 code lives only in [`windows`], behind `cfg(windows)`. Logic that does
//! not need the OS (caching, name handling) sits beside it so it can be tested
//! anywhere.

pub mod audio;
pub mod cover;
pub mod gamepad;
pub mod idle;
pub mod input;
pub mod process_cache;

#[cfg(windows)]
pub mod windows;

/// Shows a blocking error message (Windows); elsewhere it only logs.
pub fn error_box(caption: &str, text: &str) {
    #[cfg(windows)]
    windows::error_box(caption, text);
    #[cfg(not(windows))]
    tracing::error!(caption, text, "error box");
}
