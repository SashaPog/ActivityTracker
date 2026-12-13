//! The logic behind the signals (SPEC §2.4, §3.3): sound, gamepad, input and
//! what can be seen of a window. It takes plain values and knows no Win32,
//! so it is tested anywhere; `tracker-win` feeds it.
#![forbid(unsafe_code)]

pub mod audio;
pub mod background;
pub mod cover;
pub mod gamepad;
pub mod idle;
pub mod input;
