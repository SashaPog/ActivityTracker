//! Helpers shared by the tests of several crates (feature `test-support`).

pub mod rng;

/// How long a test waits for something that has to come. It only ends a test
/// that hangs: no result may depend on real time.
pub const HANG: std::time::Duration = std::time::Duration::from_secs(60);

/// The signal bits of a heartbeat from the three that tests set one by one.
pub fn signals(audio: bool, fullscreen: bool, mic: bool) -> crate::model::PassiveReason {
    use crate::model::PassiveReason;
    [
        (audio, PassiveReason::AUDIO),
        (fullscreen, PassiveReason::FULLSCREEN),
        (mic, PassiveReason::MIC),
    ]
    .into_iter()
    .filter(|(on, _)| *on)
    .fold(PassiveReason::NONE, |all, (_, bit)| all | bit)
}
