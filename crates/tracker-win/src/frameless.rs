//! Keeps Windows from painting a title bar over our own transparent windows.
//!
//! The window library leaves the caption style on an undecorated window and
//! only hides the frame. Windows can still paint that caption, with its
//! buttons, when the window gains or loses focus or is moved.

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{WM_NCACTIVATE, WM_NCDESTROY, WM_NCPAINT};

/// Undocumented messages of the themed caption painting.
const WM_NCUAHDRAWCAPTION: u32 = 0x00AE;
const WM_NCUAHDRAWFRAME: u32 = 0x00AF;

const SUBCLASS_ID: usize = 1;

/// Stops the frame painting of the window `hwnd` of this process. Must be
/// called on the thread that owns the window. False if Windows refused.
pub fn never_paint_frame(hwnd: isize) -> bool {
    let hwnd = HWND(hwnd as *mut core::ffi::c_void);
    // SAFETY: the callback has the signature Windows expects and uses no data
    // of ours; on a handle of another thread the call only fails.
    unsafe { SetWindowSubclass(hwnd, Some(procedure), SUBCLASS_ID, 0) }.as_bool()
}

unsafe extern "system" fn procedure(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _id: usize,
    _data: usize,
) -> LRESULT {
    match message {
        WM_NCPAINT | WM_NCUAHDRAWCAPTION | WM_NCUAHDRAWFRAME => LRESULT(0),
        // -1: change the active state without repainting the caption. The
        // window library still sees the message.
        // SAFETY: passes on the message Windows gave us.
        WM_NCACTIVATE => unsafe { DefSubclassProc(hwnd, message, wparam, LPARAM(-1)) },
        WM_NCDESTROY => {
            // SAFETY: removes the subclass installed above, then passes on
            // the message Windows gave us.
            unsafe {
                let _ = RemoveWindowSubclass(hwnd, Some(procedure), SUBCLASS_ID);
                DefSubclassProc(hwnd, message, wparam, lparam)
            }
        }
        // SAFETY: passes on the message Windows gave us.
        _ => unsafe { DefSubclassProc(hwnd, message, wparam, lparam) },
    }
}
