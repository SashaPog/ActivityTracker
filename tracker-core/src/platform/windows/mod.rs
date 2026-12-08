//! Win32 signal sources (SPEC §2.2). Compiled on Windows only.

pub mod events;
pub mod idle;
pub mod process;
pub mod sampler;
pub mod window;

pub use events::SystemEventsThread;
pub use idle::last_input_ms;
pub use process::{ProcessResolver, Win32Probe};
pub use sampler::Win32HeartbeatSource;
pub use window::ForegroundWindowSource;
