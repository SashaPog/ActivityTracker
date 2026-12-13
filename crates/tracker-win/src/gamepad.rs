//! XInput controllers (SPEC §2.2). Works while the game is not in front.

use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::UI::Input::XboxController::{XINPUT_STATE, XInputGetState};

use tracker_signals::gamepad::{PadProbe, PadState};

/// Reads slots with `XInputGetState`.
#[derive(Debug, Default)]
pub struct XInput;

impl PadProbe for XInput {
    fn read(&mut self, slot: usize) -> Option<PadState> {
        let mut state = XINPUT_STATE::default();
        // SAFETY: `state` is a valid out-pointer for the duration of the
        // call; a slot without a controller returns an error code.
        let res = unsafe { XInputGetState(u32::try_from(slot).ok()?, &mut state) };
        let pad = state.Gamepad;
        (res == ERROR_SUCCESS.0).then_some(PadState {
            packet: state.dwPacketNumber,
            buttons: pad.wButtons.0,
            triggers: (pad.bLeftTrigger, pad.bRightTrigger),
            left: (pad.sThumbLX, pad.sThumbLY),
            right: (pad.sThumbRX, pad.sThumbRY),
        })
    }
}

#[cfg(test)]
mod tests {
    use tracker_signals::gamepad::Gamepads;

    use super::*;

    #[test]
    fn polling_without_controllers_is_harmless() {
        let mut g = Gamepads::default();
        // The first reading of any slot is never input.
        assert_eq!(g.poll(&mut XInput, 1, 0), None);
    }
}
