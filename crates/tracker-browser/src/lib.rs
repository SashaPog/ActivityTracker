//! Browser integration (SPEC §7): the extension's messages, the connected
//! instances, which tab a window shows and which play, the pipe server and the registration
//! of the native host. `native-host` uses this crate alone.
#![forbid(unsafe_code)]

pub mod hub;
#[cfg(windows)]
pub mod pipe_server;
pub mod protocol;
pub mod registration;
pub mod stage;
pub mod tabs;

/// What `native-host` needs besides the protocol.
#[cfg(windows)]
pub mod host {
    pub use tracker_base::flavour::Flavour;
    pub use tracker_win::pipe::{PipeConn, PipeListener, current_user_sid};
}
