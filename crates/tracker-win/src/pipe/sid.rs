//! The current user's SID, for the pipe's name and its DACL.

use std::ffi::c_void;
use std::io;

use windows::Win32::Foundation::{ERROR_INSUFFICIENT_BUFFER, HANDLE, HLOCAL, LocalFree};
use windows::Win32::Security::Authorization::ConvertSidToStringSidW;
use windows::Win32::Security::{GetTokenInformation, TOKEN_QUERY, TOKEN_USER, TokenUser};
use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
use windows::core::PWSTR;

use super::handle::Owned;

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
