//! Named pipes for the native host ⇄ app link (SPEC §7.1, §7.2).
//!
//! Handles are opened for overlapped I/O: on a synchronous handle Windows
//! serializes all I/O, so a read blocked waiting for the peer would also
//! block every write. With overlapped I/O one thread can read while another
//! writes. Each call still blocks its own thread until done.

use std::ffi::c_void;
use std::io::{self, Read, Write};

use windows::Win32::Foundation::{
    CloseHandle, ERROR_BROKEN_PIPE, ERROR_INSUFFICIENT_BUFFER, ERROR_IO_PENDING, ERROR_PIPE_BUSY,
    ERROR_PIPE_CONNECTED, GENERIC_READ, GENERIC_WRITE, HANDLE, HLOCAL, INVALID_HANDLE_VALUE,
    LocalFree,
};
use windows::Win32::Security::Authorization::{
    ConvertSidToStringSidW, ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
};
use windows::Win32::Security::{
    GetTokenInformation, PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES, TOKEN_QUERY, TOKEN_USER,
    TokenUser,
};
use windows::Win32::Storage::FileSystem::{
    CreateFileW, FILE_FLAG_FIRST_PIPE_INSTANCE, FILE_FLAG_OVERLAPPED, FILE_SHARE_NONE,
    OPEN_EXISTING, PIPE_ACCESS_DUPLEX, SECURITY_IDENTIFICATION, SECURITY_SQOS_PRESENT,
};
use windows::Win32::System::IO::{CancelIoEx, GetOverlappedResult, OVERLAPPED};
use windows::Win32::System::Pipes::{
    ConnectNamedPipe, CreateNamedPipeW, PIPE_READMODE_BYTE, PIPE_REJECT_REMOTE_CLIENTS,
    PIPE_TYPE_BYTE, PIPE_UNLIMITED_INSTANCES, PIPE_WAIT, WaitNamedPipeW,
};
use windows::Win32::System::Threading::{CreateEventW, GetCurrentProcess, OpenProcessToken};
use windows::core::{HSTRING, PWSTR};

/// Pipe buffer sizes (bytes). Messages are small; a 1 MB frame just takes
/// several writes.
const PIPE_BUF: u32 = 64 * 1024;

/// A kernel handle closed on drop.
struct Owned(HANDLE);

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

/// The current user's SID as a string (`S-1-5-21-…`), for the pipe name and
/// its DACL (§7.1).
pub fn current_user_sid() -> io::Result<String> {
    let mut token = HANDLE::default();
    // SAFETY: the current-process pseudo-handle needs no closing; `token` is
    // a valid out-pointer.
    unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) }?;
    let token = Owned(token);

    let mut len = 0u32;
    // SAFETY: size query: no buffer, `len` is a valid out-pointer. It fails
    // with ERROR_INSUFFICIENT_BUFFER and sets `len`.
    let sized = unsafe { GetTokenInformation(token.0, TokenUser, None, 0, &mut len) };
    if let Err(e) = sized
        && e.code() != ERROR_INSUFFICIENT_BUFFER.to_hresult()
    {
        return Err(e.into());
    }
    // u64 elements keep the buffer aligned for TOKEN_USER.
    let mut buf = vec![0u64; (len as usize).div_ceil(8)];
    // SAFETY: `buf` holds at least `len` bytes and stays alive for the call.
    unsafe {
        GetTokenInformation(
            token.0,
            TokenUser,
            Some(buf.as_mut_ptr().cast::<c_void>()),
            len,
            &mut len,
        )
    }?;
    // SAFETY: the call filled `buf` with a TOKEN_USER (followed by the SID it
    // points into); `buf` is 8-byte aligned and outlives this borrow.
    let user = unsafe { &*buf.as_ptr().cast::<TOKEN_USER>() };
    let mut s = PWSTR::null();
    // SAFETY: `user.User.Sid` points into `buf`, which is alive; `s` is a
    // valid out-pointer and receives a LocalAlloc'd string freed below.
    unsafe { ConvertSidToStringSidW(user.User.Sid, &mut s) }?;
    // SAFETY: `s` is a valid NUL-terminated wide string from the call above.
    let sid = unsafe { s.to_string() }.map_err(|_| io::Error::other("SID is not UTF-16"));
    // SAFETY: `s` was allocated by ConvertSidToStringSidW with LocalAlloc and
    // is freed exactly once.
    unsafe { LocalFree(Some(HLOCAL(s.0.cast()))) };
    sid
}

/// One end of a connected pipe, server or client. Reads and writes may run
/// on different threads at the same time (share it in an `Arc`).
pub struct PipeConn {
    handle: Owned,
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
                Ok(h) => return Ok(PipeConn { handle: Owned(h) }),
                Err(e) if e.code() == ERROR_PIPE_BUSY.to_hresult() && attempt == 0 => {
                    // SAFETY: `wide` is a valid name; the call only waits.
                    let _ = unsafe { WaitNamedPipeW(&wide, 1000) };
                }
                Err(e) => return Err(to_io(e)),
            }
        }
        Err(io::Error::from_raw_os_error(ERROR_PIPE_BUSY.0 as i32))
    }

    /// Runs one overlapped operation and waits for it.
    fn overlapped(
        &self,
        start: impl FnOnce(*mut OVERLAPPED) -> windows::core::Result<()>,
    ) -> io::Result<u32> {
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
        let mut n = 0u32;
        // SAFETY: `ov` is the OVERLAPPED of the operation just started on
        // this handle; it and its event stay alive until the wait returns.
        unsafe { GetOverlappedResult(self.handle.0, &ov, &mut n, true) }.map_err(to_io)?;
        Ok(n)
    }

    /// Reads up to `buf.len()` bytes; `Ok(0)` when the peer closed the pipe.
    pub fn read_some(&self, buf: &mut [u8]) -> io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        let h = self.handle.0;
        let res = self.overlapped(|ov| {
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

    /// Writes all of `buf`.
    pub fn write_all_bytes(&self, mut buf: &[u8]) -> io::Result<()> {
        let h = self.handle.0;
        while !buf.is_empty() {
            let chunk = &buf[..buf.len().min(u32::MAX as usize)];
            let n = self.overlapped(|ov| {
                // SAFETY: `chunk` and `ov` stay alive until `overlapped` has
                // waited for the operation to finish.
                unsafe {
                    windows::Win32::Storage::FileSystem::WriteFile(h, Some(chunk), None, Some(ov))
                }
            })?;
            if n == 0 {
                return Err(io::ErrorKind::WriteZero.into());
            }
            buf = &buf[n as usize..];
        }
        Ok(())
    }

    /// Cancels I/O pending on this pipe from any thread, so a blocked reader
    /// returns (with an error).
    pub fn cancel(&self) {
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
}

impl PipeListener {
    /// A listener for `name`, open to the user `sid` only.
    pub fn new(name: &str, sid: &str) -> Self {
        PipeListener {
            name: HSTRING::from(name),
            // Protected DACL: generic all for this user, nobody else.
            sddl: HSTRING::from(format!("D:P(A;;GA;;;{sid})")),
            first: true,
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
        let conn = PipeConn { handle: Owned(h) };
        let res = conn.overlapped(|ov| {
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
mod tests {
    use super::*;
    use std::sync::Arc;

    fn test_pipe_name(tag: &str) -> String {
        format!(
            r"\\.\pipe\activity-tracker-test-{tag}-{}",
            std::process::id()
        )
    }

    /// Tries until the server has created the pipe.
    fn connect_once_there(name: &str) -> PipeConn {
        loop {
            match PipeConn::connect(name) {
                Ok(c) => return c,
                Err(_) => std::thread::sleep(std::time::Duration::from_millis(1)),
            }
        }
    }

    #[test]
    fn sid_looks_like_a_sid() {
        let sid = current_user_sid().unwrap();
        assert!(sid.starts_with("S-1-"), "{sid}");
    }

    #[test]
    fn client_and_server_exchange_bytes_both_ways_at_once() {
        let name = test_pipe_name("conn");
        let sid = current_user_sid().unwrap();
        let mut listener = PipeListener::new(&name, &sid);
        let server = std::thread::spawn(move || {
            let conn = Arc::new(listener.accept().unwrap());
            // Read blocks in one thread while the other writes.
            let reader = Arc::clone(&conn);
            let r = std::thread::spawn(move || {
                let mut buf = [0u8; 5];
                (&*reader).read_exact(&mut buf).unwrap();
                buf
            });
            (&*conn).write_all(b"from server").unwrap();
            r.join().unwrap()
        });
        let client = connect_once_there(&name);
        let mut buf = [0u8; 11];
        (&client).read_exact(&mut buf).unwrap();
        assert_eq!(&buf, b"from server");
        (&client).write_all(b"hello").unwrap();
        assert_eq!(&server.join().unwrap(), b"hello");
        // Server gone: the client reads end of stream.
        let mut one = [0u8; 1];
        assert_eq!((&client).read(&mut one).unwrap(), 0);
    }

    #[test]
    fn connecting_to_a_missing_pipe_fails() {
        assert!(PipeConn::connect(&test_pipe_name("missing")).is_err());
    }

    #[test]
    fn a_second_owner_of_the_name_is_refused() {
        let name = test_pipe_name("squat");
        let sid = current_user_sid().unwrap();
        let mut a = PipeListener::new(&name, &sid);
        // A connected client shows that the first instance exists.
        let server = std::thread::spawn(move || a.accept());
        let _client = connect_once_there(&name);
        let _conn = server.join().unwrap().unwrap();
        let mut b = PipeListener::new(&name, &sid);
        assert!(b.accept().is_err());
    }
}
