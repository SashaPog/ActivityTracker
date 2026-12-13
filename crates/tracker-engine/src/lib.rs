//! The engine: turns one heartbeat a second into stored segments (SPEC §2, §3).
//! `collector` decides, `runtime` runs it on its threads. It knows no Win32
//! and no statistics; the shell gives it the sources.
#![forbid(unsafe_code)]

pub mod collector;
pub mod runtime;
