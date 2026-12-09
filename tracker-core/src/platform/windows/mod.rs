//! Win32 signal sources (SPEC §2.2). Compiled on Windows only.

pub mod events;
pub mod idle;
pub mod process;
pub mod raw_input;
pub mod sampler;
pub mod window;

pub use events::SystemEventsThread;
pub use idle::{OsLastInput, last_input, last_input_ms};
pub use process::{ProcessResolver, Win32Probe, current_process_elevated};
pub use sampler::Win32HeartbeatSource;
pub use window::ForegroundWindowSource;
