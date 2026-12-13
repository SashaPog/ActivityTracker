//! Raw Input registration and header reading (SPEC §2.2.1).
//!
//! Keyboard and mouse input is registered with `RIDEV_INPUTSINK` to the
//! hidden system-events window, so `WM_INPUT` arrives while other apps are
//! focused. Only the `RAWINPUTHEADER` is read: a NULL device handle marks
//! synthetic input (`SendInput` and similar).

use windows::Win32::Foundation::HWND;
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::UI::Input::{
    GetRawInputData, GetRegisteredRawInputDevices, HRAWINPUT, RAWINPUTDEVICE, RAWINPUTDEVICE_FLAGS,
    RAWINPUTHEADER, RID_HEADER, RIDEV_INPUTSINK, RIDEV_REMOVE, RIM_TYPEKEYBOARD, RIM_TYPEMOUSE,
    RegisterRawInputDevices,
};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};

use tracker_base::error::{Error, Result};

/// HID usage page "generic desktop".
const USAGE_PAGE_GENERIC: u16 = 0x01;
/// HID usage: mouse.
const USAGE_MOUSE: u16 = 0x02;
/// HID usage: keyboard.
const USAGE_KEYBOARD: u16 = 0x06;

/// Posted to the events window to register Raw Input again after the
/// registration was found replaced.
pub const WM_REREGISTER_RAW_INPUT: u32 = WM_APP + 1;

fn devices(flags: RAWINPUTDEVICE_FLAGS, target: HWND) -> [RAWINPUTDEVICE; 2] {
    [USAGE_MOUSE, USAGE_KEYBOARD].map(|usage| RAWINPUTDEVICE {
        usUsagePage: USAGE_PAGE_GENERIC,
        usUsage: usage,
        dwFlags: flags,
        hwndTarget: target,
    })
}

const DEVICE_SIZE: u32 = size_of::<RAWINPUTDEVICE>() as u32;

/// Registers keyboard and mouse Raw Input to `hwnd`, also in the background.
pub fn register(hwnd: HWND) -> Result<()> {
    let devs = devices(RIDEV_INPUTSINK, hwnd);
    // SAFETY: `devs` is a valid array of initialized RAWINPUTDEVICE with the
    // size passed; `hwnd` is a window of this process.
    unsafe { RegisterRawInputDevices(&devs, DEVICE_SIZE) }.map_err(|e| Error::Os {
        api: "RegisterRawInputDevices",
        code: e.code().0,
    })
}

/// Asks the window `target` (on its own thread) to register again.
pub fn request_reregister(target: isize) {
    // SAFETY: posting to a window that no longer exists just fails.
    let posted = unsafe {
        PostMessageW(
            Some(HWND(target as *mut core::ffi::c_void)),
            WM_REREGISTER_RAW_INPUT,
            WPARAM(0),
            LPARAM(0),
        )
    };
    if let Err(e) = posted {
        tracing::debug!(code = e.code().0, "raw input re-register request failed");
    }
}

/// Removes this process's keyboard and mouse Raw Input registration.
pub fn unregister() {
    // RIDEV_REMOVE requires a NULL target.
    let devs = devices(RIDEV_REMOVE, HWND::default());
    // SAFETY: as in `register`; removal takes no window.
    if let Err(e) = unsafe { RegisterRawInputDevices(&devs, DEVICE_SIZE) } {
        tracing::debug!(code = e.code().0, "raw input removal failed");
    }
}

/// True if both keyboard and mouse are registered to the window `target`
/// with `RIDEV_INPUTSINK`. Errors read as "not registered".
pub fn is_registered_to(target: isize) -> bool {
    // A process rarely registers more than a few usages; 16 is plenty.
    let mut buf = [RAWINPUTDEVICE::default(); 16];
    let mut count = u32::try_from(buf.len()).unwrap_or(0);
    // SAFETY: `buf` holds `count` writable entries of DEVICE_SIZE bytes.
    let n = unsafe {
        GetRegisteredRawInputDevices(Some(buf.as_mut_ptr()), &raw mut count, DEVICE_SIZE)
    };
    if n == u32::MAX {
        return false;
    }
    let got = buf.get(..n as usize).unwrap_or(&[]);
    [USAGE_MOUSE, USAGE_KEYBOARD].iter().all(|&usage| {
        got.iter().any(|d| {
            d.usUsagePage == USAGE_PAGE_GENERIC
                && d.usUsage == usage
                && d.hwndTarget.0 as isize == target
                && d.dwFlags.0 & RIDEV_INPUTSINK.0 != 0
        })
    })
}

/// For a `WM_INPUT` `lParam`: `Some(true)` for keyboard/mouse input from a
/// physical device, `Some(false)` for synthetic input (NULL device), `None`
/// for other input or if the header cannot be read.
pub fn is_physical(lparam: isize) -> Option<bool> {
    let mut header = RAWINPUTHEADER::default();
    let header_size = size_of::<RAWINPUTHEADER>() as u32;
    let mut size = header_size;
    // SAFETY: `lparam` is the HRAWINPUT of the WM_INPUT being handled;
    // `header` is writable for `size` bytes.
    let read = unsafe {
        GetRawInputData(
            HRAWINPUT(lparam as *mut core::ffi::c_void),
            RID_HEADER,
            Some((&raw mut header).cast()),
            &raw mut size,
            header_size,
        )
    };
    if read == u32::MAX || read == 0 {
        return None;
    }
    let kind = header.dwType;
    if kind != RIM_TYPEMOUSE.0 && kind != RIM_TYPEKEYBOARD.0 {
        return None;
    }
    Some(!header.hDevice.is_invalid())
}
