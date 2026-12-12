//! Win32 signal sources (SPEC §2.2). Compiled on Windows only.

pub mod audio;
pub mod background;
pub mod dialog;
pub mod events;
pub mod fullscreen;
pub mod gamepad;
pub mod idle;
pub mod instance;
pub mod pipe;
pub mod process;
pub mod raw_input;
pub mod registry;
pub mod sampler;
pub mod window;

pub use dialog::error_box;
pub use events::SystemEventsThread;
pub use idle::{OsLastInput, last_input, last_input_ms};
pub use instance::instance_running;
pub use process::{ProcessResolver, Win32Probe, current_process_elevated};
pub use sampler::Win32HeartbeatSource;
pub use window::{ForegroundWindowSource, foreground_rect};
