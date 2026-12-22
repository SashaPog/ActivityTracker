//! Named pipes for the native host ⇄ app link (SPEC §7.1, §7.2).
//!
//! Handles are opened for overlapped I/O: on a synchronous handle Windows
//! serializes all I/O, so a read blocked waiting for the peer would also
//! block every write. With overlapped I/O one thread can read while another
//! writes. Each call still blocks its own thread until done, unless the
//! pipe has a [`Stop`], which ends every wait, or the wait is a write, which
//! gives up after [`WRITE_LIMIT`]: a peer that does not read can't hold a
//! thread for ever.

use std::io::{self, Read, Write};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use windows::Win32::Foundation::{
    ERROR_BROKEN_PIPE, ERROR_IO_PENDING, ERROR_PIPE_BUSY, ERROR_PIPE_CONNECTED, GENERIC_READ,
    GENERIC_WRITE, HANDLE, HLOCAL, INVALID_HANDLE_VALUE, LocalFree, WAIT_OBJECT_0, WAIT_TIMEOUT,
};
use windows::Win32::Security::Authorization::{
    ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
};
use windows::Win32::Security::{PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES};
use windows::Win32::Storage::FileSystem::{
    CreateFileW, FILE_FLAG_FIRST_PIPE_INSTANCE, FILE_FLAG_OVERLAPPED, FILE_SHARE_NONE,
    OPEN_EXISTING, PIPE_ACCESS_DUPLEX, SECURITY_IDENTIFICATION, SECURITY_SQOS_PRESENT,
};
use windows::Win32::System::IO::{CancelIoEx, GetOverlappedResult, OVERLAPPED};
use windows::Win32::System::Pipes::{
    ConnectNamedPipe, CreateNamedPipeW, PIPE_READMODE_BYTE, PIPE_REJECT_REMOTE_CLIENTS,
    PIPE_TYPE_BYTE, PIPE_UNLIMITED_INSTANCES, PIPE_WAIT, WaitNamedPipeW,
};
use windows::Win32::System::Threading::{CreateEventW, INFINITE, WaitForMultipleObjects};
use windows::core::HSTRING;

mod handle;
mod sid;

use handle::Owned;
pub use handle::Stop;
pub use sid::current_user_sid;

/// Pipe buffer sizes (bytes). Messages are small; a 1 MB frame just takes
/// several writes.
const PIPE_BUF: u32 = 64 * 1024;

/// How long a write may wait for a peer that does not read.
const WRITE_LIMIT: Duration = Duration::from_secs(5);

/// One end of a connected pipe, server or client. Reads and writes may run
/// on different threads at the same time (share it in an `Arc`).
pub struct PipeConn {
    handle: Owned,
    /// Ends every wait of this pipe when set.
    stop: Option<Arc<Stop>>,
    /// [`cancel`](Self::cancel) was called: no operation starts any more.
    cancelled: AtomicBool,
    /// How long a write waits for the peer to read.
    write_limit: Duration,
}

/// The error of an operation that was ended by a stop or a cancel. Not
/// `Interrupted`: readers take that for "try again".
const ENDED: io::ErrorKind = io::ErrorKind::ConnectionAborted;

/// Why a wait for an operation ended.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Ended {
    Done,
    Stopped,
    TimedOut,
}

impl PipeConn {
    /// Connects to the server pipe `name`. Fails at once when it does not
    /// exist; waits up to 1 s when all its instances are busy.
    pub fn connect(name: &str) -> io::Result<PipeConn> {
        let wide = HSTRING::from(name);
        for attempt in 0..2 {
            // SAFETY: `wide` is a valid NUL-terminated name alive for the
            // call; no security attributes or template.
            let res = unsafe {
                CreateFileW(
                    &wide,
                    GENERIC_READ.0 | GENERIC_WRITE.0,
                    FILE_SHARE_NONE,
                    None,
                    OPEN_EXISTING,
                    FILE_FLAG_OVERLAPPED | SECURITY_SQOS_PRESENT | SECURITY_IDENTIFICATION,
                    None,
                )
            };
            match res {
                Ok(h) => return Ok(PipeConn::new(h, None)),
                Err(e) if e.code() == ERROR_PIPE_BUSY.to_hresult() && attempt == 0 => {
                    // SAFETY: `wide` is a valid name; the call only waits.
                    let _ = unsafe { WaitNamedPipeW(&wide, 1000) };
                }
                Err(e) => return Err(to_io(e)),
            }
        }
        Err(io::Error::from_raw_os_error(ERROR_PIPE_BUSY.0 as i32))
    }

    fn new(handle: HANDLE, stop: Option<Arc<Stop>>) -> Self {
        Self {
            handle: Owned(handle),
            stop,
            cancelled: AtomicBool::new(false),
            write_limit: WRITE_LIMIT,
        }
    }

    #[cfg(test)]
    fn with_write_limit(self, write_limit: Duration) -> Self {
        Self {
            write_limit,
            ..self
        }
    }

    /// Whether no operation may start: the stop was triggered, or the pipe
    /// was cancelled.
    fn is_ended(&self) -> bool {
        self.cancelled.load(Ordering::SeqCst) || self.stop.as_ref().is_some_and(|s| s.is_set())
    }

    /// Waits for the event of an operation, the stop, and `limit`.
    fn wait(&self, event: HANDLE, limit: Option<Duration>) -> Ended {
        let ms = limit.map_or(INFINITE, |l| {
            u32::try_from(l.as_millis()).unwrap_or(INFINITE - 1)
        });
        let handles = [Some(event), self.stop.as_ref().map(|s| s.0.0)];
        let list: Vec<HANDLE> = handles.into_iter().flatten().collect();
        // SAFETY: the handles are valid events that outlive the call.
        let r = unsafe { WaitForMultipleObjects(&list, false, ms) };
        if r == WAIT_OBJECT_0 {
            Ended::Done
        } else if r == WAIT_TIMEOUT {
            Ended::TimedOut
        } else if r.0 == WAIT_OBJECT_0.0 + 1 {
            Ended::Stopped
        } else {
            // A failed wait: let the result of the operation tell.
            Ended::Done
        }
    }

    /// Runs one overlapped operation and waits for it, until the stop, and
    /// until `limit` if given.
    fn overlapped(
        &self,
        limit: Option<Duration>,
        start: impl FnOnce(*mut OVERLAPPED) -> windows::core::Result<()>,
    ) -> io::Result<u32> {
        if self.is_ended() {
            return Err(ENDED.into());
        }
        // SAFETY: an unnamed manual-reset event with default security.
        let event = Owned(unsafe { CreateEventW(None, true, false, None) }.map_err(to_io)?);
        let mut ov = OVERLAPPED {
            hEvent: event.0,
            ..Default::default()
        };
        if let Err(e) = start(&mut ov)
            && e.code() != ERROR_IO_PENDING.to_hresult()
        {
            return Err(to_io(e));
        }
        let ended = self.wait(event.0, limit);
        if ended != Ended::Done {
            // SAFETY: `ov` belongs to the operation started above on this handle.
            let _ = unsafe { CancelIoEx(self.handle.0, Some(&ov)) };
        }
        let mut n = 0u32;
        // SAFETY: `ov` is the OVERLAPPED of the operation just started on
        // this handle; it and its event stay alive until this returns, which
        // after a cancel is when the cancel is done.
        let result = unsafe { GetOverlappedResult(self.handle.0, &ov, &mut n, true) };
        match ended {
            Ended::Stopped => Err(ENDED.into()),
            Ended::TimedOut => Err(io::ErrorKind::TimedOut.into()),
            Ended::Done => result.map(|()| n).map_err(to_io),
        }
    }

    /// Reads up to `buf.len()` bytes; `Ok(0)` when the peer closed the pipe.
    pub fn read_some(&self, buf: &mut [u8]) -> io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        let h = self.handle.0;
        let res = self.overlapped(None, |ov| {
            // SAFETY: `buf` and `ov` stay alive until `overlapped` has waited
            // for the operation to finish.
            unsafe { windows::Win32::Storage::FileSystem::ReadFile(h, Some(buf), None, Some(ov)) }
        });
        match res {
            Ok(n) => Ok(n as usize),
            Err(e) if is_closed(&e) => Ok(0),
            Err(e) => Err(e),
        }
    }

    /// Writes all of `buf`. A write that waits longer than [`WRITE_LIMIT`]
    /// for the peer to read fails with `TimedOut`; the frame is then partly
    /// written, so the connection is of no use any more.
    pub fn write_all_bytes(&self, mut buf: &[u8]) -> io::Result<()> {
        let h = self.handle.0;
        while !buf.is_empty() {
            let (chunk, _) = buf.split_at(buf.len().min(u32::MAX as usize));
            let n = self.overlapped(Some(self.write_limit), |ov| {
                // SAFETY: `chunk` and `ov` stay alive until `overlapped` has
                // waited for the operation to finish.
                unsafe {
                    windows::Win32::Storage::FileSystem::WriteFile(h, Some(chunk), None, Some(ov))
                }
            })?;
            if n == 0 {
                return Err(io::ErrorKind::WriteZero.into());
            }
            buf = buf.get(n as usize..).unwrap_or_default();
        }
        Ok(())
    }

    /// Cancels I/O pending on this pipe from any thread, so a blocked reader
    /// returns (with an error), and starts none again.
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::SeqCst);
        // SAFETY: the handle is valid; no OVERLAPPED = cancel all of its I/O.
        let _ = unsafe { CancelIoEx(self.handle.0, None) };
    }
}

/// A Win32 error as an `io::Error` with the plain Win32 code (the `From`
/// impl keeps the HRESULT, which `raw_os_error` comparisons would miss).
fn to_io(e: windows::core::Error) -> io::Error {
    let code = e.code().0 as u32;
    if code & 0xFFFF_0000 == 0x8007_0000 {
        io::Error::from_raw_os_error((code & 0xFFFF) as i32)
    } else {
        io::Error::other(e)
    }
}

/// Whether an error means the peer closed the pipe.
fn is_closed(e: &io::Error) -> bool {
    e.raw_os_error() == Some(ERROR_BROKEN_PIPE.0 as i32)
}

/// `Read` / `Write` over a shared `&PipeConn`.
impl Read for &PipeConn {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.read_some(buf)
    }
}

impl Write for &PipeConn {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.write_all_bytes(buf)?;
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// The server side: creates pipe instances that only the given user can
/// open, local clients only (§7.2).
pub struct PipeListener {
    name: HSTRING,
    sddl: HSTRING,
    first: bool,
    stop: Option<Arc<Stop>>,
}

impl PipeListener {
    /// A listener for `name`, open to the user `sid` only.
    pub fn new(name: &str, sid: &str) -> Self {
        PipeListener {
            name: HSTRING::from(name),
            // Protected DACL: generic all for this user, nobody else.
            sddl: HSTRING::from(format!("D:P(A;;GA;;;{sid})")),
            first: true,
            stop: None,
        }
    }

    /// With a stop: `accept` and every connection it returns end their waits
    /// when it is triggered.
    #[must_use]
    pub fn with_stop(self, stop: Arc<Stop>) -> Self {
        Self {
            stop: Some(stop),
            ..self
        }
    }

    /// Creates a pipe instance and waits for a client. The first instance is
    /// created with `FILE_FLAG_FIRST_PIPE_INSTANCE`, so it fails if another
    /// process already owns the name.
    pub fn accept(&mut self) -> io::Result<PipeConn> {
        let mut sd = PSECURITY_DESCRIPTOR::default();
        // SAFETY: `sddl` is a valid NUL-terminated string; `sd` receives a
        // LocalAlloc'd descriptor freed below.
        unsafe {
            ConvertStringSecurityDescriptorToSecurityDescriptorW(
                &self.sddl,
                SDDL_REVISION_1,
                &mut sd,
                None,
            )
        }?;
        let sa = SECURITY_ATTRIBUTES {
            nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: sd.0,
            bInheritHandle: false.into(),
        };
        let mut open_mode = PIPE_ACCESS_DUPLEX | FILE_FLAG_OVERLAPPED;
        if self.first {
            open_mode |= FILE_FLAG_FIRST_PIPE_INSTANCE;
        }
        // SAFETY: `name` is valid; `sa` and the descriptor it points to are
        // alive for the call.
        let h = unsafe {
            CreateNamedPipeW(
                &self.name,
                open_mode,
                PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS,
                PIPE_UNLIMITED_INSTANCES,
                PIPE_BUF,
                PIPE_BUF,
                0,
                Some(&sa),
            )
        };
        // SAFETY: `sd` came from the conversion above and is freed once.
        unsafe { LocalFree(Some(HLOCAL(sd.0))) };
        if h == INVALID_HANDLE_VALUE {
            return Err(io::Error::last_os_error());
        }
        self.first = false;
        let conn = PipeConn::new(h, self.stop.clone());
        let res = conn.overlapped(None, |ov| {
            // SAFETY: `ov` stays alive until `overlapped` has waited.
            unsafe { ConnectNamedPipe(h, Some(ov)) }
        });
        match res {
            Ok(_) => Ok(conn),
            // A client connected between create and connect.
            Err(e) if e.raw_os_error() == Some(ERROR_PIPE_CONNECTED.0 as i32) => Ok(conn),
            Err(e) => Err(e),
        }
    }
}

#[cfg(test)]
mod tests;
