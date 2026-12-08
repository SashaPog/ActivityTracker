//! OS-facing signal sources (SPEC §2.2).
//!
//! Win32 code lives only in [`windows`], behind `cfg(windows)`. Logic that does
//! not need the OS (caching, name handling) sits beside it so it can be tested
//! anywhere.

pub mod idle;
pub mod input;
pub mod process_cache;

#[cfg(windows)]
pub mod windows;
