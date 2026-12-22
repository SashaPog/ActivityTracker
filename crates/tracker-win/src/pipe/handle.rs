//! Kernel handles of the pipes: the owner that closes them, and the [`Stop`]
//! that ends every wait.

use std::io;
use std::sync::Arc;
use std::time::Duration;

use windows::Win32::Foundation::{CloseHandle, HANDLE, WAIT_OBJECT_0};
use windows::Win32::System::Threading::{CreateEventW, INFINITE, SetEvent, WaitForSingleObject};

use super::to_io;

/// A kernel handle closed on drop.
pub(super) struct Owned(pub(super) HANDLE);

// SAFETY: a kernel handle is a process-wide value; Win32 file and pipe calls
// on it are thread-safe. The handle is closed only once, on drop.
unsafe impl Send for Owned {}
// SAFETY: as above; overlapped I/O from several threads at once is allowed.
unsafe impl Sync for Owned {}

impl Drop for Owned {
    fn drop(&mut self) {
        // SAFETY: the handle is valid, owned by this value only, and closed
        // exactly once here.
        let _ = unsafe { CloseHandle(self.0) };
    }
}

/// Ends the waits of every pipe that holds it: the ones blocked now return,
/// and none starts again. Set once, for good.
pub struct Stop(pub(super) Owned);

impl Stop {
    pub fn new() -> io::Result<Arc<Self>> {
        // SAFETY: an unnamed manual-reset event with default security.
        let event = unsafe { CreateEventW(None, true, false, None) }.map_err(to_io)?;
        Ok(Arc::new(Self(Owned(event))))
    }

    pub fn trigger(&self) {
        // SAFETY: the event handle is valid for as long as `self`.
        let _ = unsafe { SetEvent(self.0.0) };
    }

    pub fn is_set(&self) -> bool {
        self.wait(Duration::ZERO)
    }

    /// Waits up to `limit` for [`trigger`](Self::trigger); true if it came.
    pub fn wait(&self, limit: Duration) -> bool {
        let ms = u32::try_from(limit.as_millis()).unwrap_or(INFINITE - 1);
        // SAFETY: the event handle is valid for as long as `self`.
        let r = unsafe { WaitForSingleObject(self.0.0, ms) };
        r == WAIT_OBJECT_0
    }
}
