//! Everything that talks to Windows (SPEC §2.2): signal sources, system
//! events, pipes, registry. The only crate where `unsafe` is allowed; empty
//! on other systems. What the values mean is decided in `tracker-signals`.
#![cfg(windows)]

pub mod audio;
mod audio_endpoint;
pub mod background;
pub mod clock;
pub mod dialog;
pub mod events;
pub mod frameless;
pub mod fullscreen;
pub mod gamepad;
pub mod idle;
pub mod input_source;
pub mod instance;
pub mod passive;
pub mod pipe;
pub mod process;
pub mod process_cache;
mod pump;
pub mod raw_input;
pub mod recent;
pub mod registry;
pub mod sampler;
pub mod window;

pub use dialog::error_box;
pub use events::SystemEventsThread;
pub use frameless::never_paint_frame;
pub use idle::{OsLastInput, last_input, last_input_ms};
pub use instance::instance_running;
pub use process::{ProcessResolver, Win32Probe, current_process_elevated};
pub use sampler::Win32HeartbeatSource;
pub use window::{ForegroundWindowSource, foreground_rect};
