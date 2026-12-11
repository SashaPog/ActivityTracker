//! Browser integration (SPEC §7): the extension's messages, the connected
//! instances, the pipe server and the host registration.

pub mod hub;
#[cfg(windows)]
pub mod pipe_server;
pub mod protocol;
pub mod psl;
pub mod registration;
pub mod title;
pub mod url;
