//! The message loop of the events thread: rests after input, so that a moving
//! mouse does not wake it for every message.

use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, GetMessageW, MSG, MSG_WAIT_FOR_MULTIPLE_OBJECTS_EX_FLAGS,
    MsgWaitForMultipleObjectsEx, PM_REMOVE, PeekMessageW, QS_ALLINPUT, QS_RAWINPUT,
    QUEUE_STATUS_FLAGS, WM_INPUT, WM_QUIT,
};

/// The rest after input. Below the sampler's second and the time after which
/// input counts as synthetic (`SYNTHETIC_SETTLE_MS`), so neither sees it.
pub const INPUT_REST_MS: u32 = 500;

/// Handles the thread's messages until `WM_QUIT`.
///
/// A moving mouse sends an input message up to 1000 times a second, and
/// waking up for each costs far more than reading it (task P.7). So after
/// input the thread rests for [`INPUT_REST_MS`] and takes what came meanwhile
/// in one go. Every other message ends the rest at once.
pub fn pump_messages() {
    let mut msg = MSG::default();
    // SAFETY: `msg` is a valid out-pointer; GetMessageW returns 0 on
    // WM_QUIT and -1 on error, both of which end the loop.
    while unsafe { GetMessageW(&raw mut msg, None, 0, 0) }.0 > 0 {
        let mut input = dispatch(&msg);
        // SAFETY: `msg` is a valid out-pointer.
        while unsafe { PeekMessageW(&raw mut msg, None, 0, 0, PM_REMOVE) }.as_bool() {
            if msg.message == WM_QUIT {
                return;
            }
            input |= dispatch(&msg);
        }
        if input {
            let others = QUEUE_STATUS_FLAGS(QS_ALLINPUT.0 & !QS_RAWINPUT.0);
            // SAFETY: waits for no handles, only for this thread's queue.
            unsafe {
                MsgWaitForMultipleObjectsEx(
                    None,
                    INPUT_REST_MS,
                    others,
                    MSG_WAIT_FOR_MULTIPLE_OBJECTS_EX_FLAGS(0),
                )
            };
        }
    }
}

/// Hands `msg` to its window; true if it was Raw Input.
fn dispatch(msg: &MSG) -> bool {
    // SAFETY: `msg` was filled by GetMessageW or PeekMessageW.
    unsafe { DispatchMessageW(msg) };
    msg.message == WM_INPUT
}
