//! Keyboard/mouse idle source via `GetLastInputInfo` (SPEC §2.2).
//!
//! The tick → wall conversion is in [`crate::platform::idle`].

use windows::Win32::System::SystemInformation::GetTickCount64;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};

use crate::platform::idle::last_input_wall_ms;
use crate::{Error, Result};

/// Wall-clock time (UTC epoch ms) of the last keyboard/mouse input in this
/// session. `now_ms` is the caller's current wall clock.
///
/// Allocation-free; two cheap syscalls.
pub fn last_input_ms(now_ms: i64) -> Result<i64> {
    let mut info = LASTINPUTINFO {
        cbSize: size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };
    // SAFETY: `info` is a valid, writable LASTINPUTINFO with `cbSize` set, as
    // the API requires; the pointer does not outlive this call.
    unsafe { GetLastInputInfo(&mut info) }
        .ok()
        .map_err(|e| Error::Os {
            api: "GetLastInputInfo",
            code: e.code().0,
        })?;
    // Read the tick count after the input tick, so it is never behind it.
    // SAFETY: GetTickCount64 takes no arguments and cannot fail.
    let now_tick = unsafe { GetTickCount64() };
    Ok(last_input_wall_ms(now_ms, now_tick, info.dwTime))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Clock, SystemClock};

    #[test]
    fn last_input_is_not_in_the_future() {
        let now = SystemClock::new().now_ms();
        let last = last_input_ms(now).expect("GetLastInputInfo");
        assert!(last <= now);
    }

    /// Prints the current idle time. Run with
    /// `cargo test -p tracker-core -- --ignored --nocapture idle_smoke`
    #[test]
    #[ignore = "needs an interactive desktop"]
    fn idle_smoke() {
        let now = SystemClock::new().now_ms();
        let last = last_input_ms(now).expect("GetLastInputInfo");
        println!("idle for {} ms", now - last);
    }
}
