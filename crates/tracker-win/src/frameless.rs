//! Keeps Windows from painting a title bar over our own transparent windows.
//!
//! The window library leaves the caption style on an undecorated window and
//! only hides the frame. Windows still paints that caption, with its buttons,
//! e.g. when the window is dragged. So the style goes, also each time the
//! library sets it again, and the frame painting messages are swallowed.

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{
    GWL_STYLE, GetWindowLongPtrW, STYLESTRUCT, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE,
    SWP_NOSIZE, SWP_NOZORDER, SetWindowLongPtrW, SetWindowPos, WM_NCACTIVATE, WM_NCDESTROY,
    WM_NCPAINT, WM_STYLECHANGING, WS_CAPTION, WS_MAXIMIZEBOX, WS_MINIMIZEBOX, WS_POPUP, WS_SYSMENU,
};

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
    let hooked = unsafe { SetWindowSubclass(hwnd, Some(procedure), SUBCLASS_ID, 0) };
    hooked.as_bool() && apply_style(hwnd)
}

/// Sets the style the window has once more, which passes it through
/// [`without_caption`], and has Windows take note.
fn apply_style(hwnd: HWND) -> bool {
    let flags = SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE;
    // SAFETY: reads and writes the style of a window of this process; a stale
    // handle only makes the calls fail.
    unsafe {
        let style = GetWindowLongPtrW(hwnd, GWL_STYLE);
        SetWindowLongPtrW(hwnd, GWL_STYLE, style);
        SetWindowPos(hwnd, None, 0, 0, 0, 0, flags).is_ok()
    }
}

/// `style` as a window with nothing for Windows to paint around it.
fn without_caption(style: u32) -> u32 {
    let caption = WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_MAXIMIZEBOX;
    (style & !caption.0) | WS_POPUP.0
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
        WM_STYLECHANGING if wparam.0 as i32 == GWL_STYLE.0 => {
            // SAFETY: with this message `lparam` points to the styles, ours
            // to change until we return; then the message is passed on.
            unsafe {
                if let Some(styles) = (lparam.0 as *mut STYLESTRUCT).as_mut() {
                    styles.styleNew = without_caption(styles.styleNew);
                }
                DefSubclassProc(hwnd, message, wparam, lparam)
            }
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_caption_and_its_buttons_go_and_nothing_else() {
        let visible = 0x1000_0000;
        let caption = WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_MAXIMIZEBOX;
        assert_eq!(without_caption(visible | caption.0), visible | WS_POPUP.0);
    }
}
