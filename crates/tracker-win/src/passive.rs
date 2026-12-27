//! The passive signals for the sampler: sound, microphone, fullscreen,
//! gamepad, and the apps that are heard beside the one in front. Each
//! belongs to a module (`docs/ARCHITECTURE.md` §10); one that is off
//! makes no call to Windows and sets no bit.

use std::sync::Arc;

use tracker_base::model::{AudioSource as Heard, PassiveReason, WindowInfo};
use tracker_base::modules::{ModuleId, ModuleSet};
use tracker_signals::gamepad::{Gamepads, PadProbe};

use super::audio::{AudioSource, Listen};
use super::background::BackgroundSource;
use super::fullscreen::is_fullscreen;
use super::gamepad::XInput;

/// What the sources saw in one tick.
#[derive(Debug, Default)]
pub struct Passive {
    pub signals: PassiveReason,
    pub last_gamepad_ms: Option<i64>,
    pub audible_others: Arc<[Heard]>,
}

#[derive(Default)]
pub struct PassiveSources {
    audio: AudioSource,
    background: BackgroundSource,
    gamepads: Gamepads,
}

impl PassiveSources {
    /// Samples what `on` allows, with the window in front.
    pub fn sample(
        &mut self,
        on: ModuleSet,
        window: Option<&WindowInfo>,
        ts_ms: i64,
        mono_ms: u64,
    ) -> Passive {
        let mut seen = self.sample_audio(on, window, mono_ms);
        if on.contains(ModuleId::Fullscreen) && window.is_some_and(is_fullscreen) {
            seen.signals |= PassiveReason::FULLSCREEN;
        }
        seen.last_gamepad_ms = poll_gamepads(
            on.contains(ModuleId::Gamepad),
            &mut self.gamepads,
            &mut XInput,
            (ts_ms, mono_ms),
        );
        seen
    }

    /// Sound, microphone and the apps beside the one in front. Sound and
    /// microphone read the same audio service, but each only as far as its
    /// own module is on.
    fn sample_audio(
        &mut self,
        on: ModuleSet,
        window: Option<&WindowInfo>,
        mono_ms: u64,
    ) -> Passive {
        let listen = Listen::of(on);
        let mut seen = Passive::default();
        let Some(audio) = self.audio.update(mono_ms, listen) else {
            return seen;
        };
        if window.is_some_and(|w| audio.is_audible(w, mono_ms)) {
            seen.signals |= PassiveReason::AUDIO;
        }
        if audio.mic_active() {
            seen.signals |= if window.is_some_and(|w| audio.records(w, mono_ms)) {
                PassiveReason::MIC
            } else {
                PassiveReason::CALL_ELSEWHERE
            };
        }
        if on.contains(ModuleId::Background) {
            seen.audible_others = self.background.sample(audio, window, mono_ms);
        }
        seen
    }

    /// Whether COM for the audio is held.
    #[cfg(test)]
    fn audio_is_open(&self) -> bool {
        self.audio.is_open()
    }
}

/// The last gamepad input; with the module off nothing is read and what was
/// known is forgotten, so a pad that comes back starts from its first reading.
fn poll_gamepads(
    on: bool,
    pads: &mut Gamepads,
    probe: &mut impl PadProbe,
    (ts_ms, mono_ms): (i64, u64),
) -> Option<i64> {
    if !on {
        *pads = Gamepads::default();
        return None;
    }
    pads.poll(probe, ts_ms, mono_ms)
}

#[cfg(test)]
mod tests {
    use tracker_signals::gamepad::PadState;

    use super::*;

    /// Counts the readings.
    #[derive(Default)]
    struct Counting(usize);

    impl PadProbe for Counting {
        fn read(&mut self, _: usize) -> Option<PadState> {
            self.0 += 1;
            None
        }
    }

    fn only(ids: &[ModuleId]) -> ModuleSet {
        ids.iter().copied().collect()
    }

    #[test]
    fn a_gamepad_that_is_off_is_not_read() {
        let mut pads = Gamepads::default();
        let mut probe = Counting::default();
        assert_eq!(poll_gamepads(false, &mut pads, &mut probe, (1, 0)), None);
        assert_eq!(probe.0, 0);
        poll_gamepads(true, &mut pads, &mut probe, (2, 1000));
        assert!(probe.0 > 0);
    }

    #[test]
    fn sound_and_microphone_are_listened_to_separately() {
        let both = [ModuleId::Sound, ModuleId::Microphone];
        for (sound, mic) in [(false, false), (true, false), (false, true), (true, true)] {
            let on: Vec<_> = both
                .iter()
                .zip([sound, mic])
                .filter_map(|(id, on)| on.then_some(*id))
                .collect();
            let listen = Listen::of(only(&on));
            assert_eq!((listen.sound, listen.mic), (sound, mic));
            assert_eq!(listen.any(), sound || mic);
        }
        // The other modules say nothing about it.
        let listen = Listen::of(ModuleSet::all().with(ModuleId::Sound, false));
        assert_eq!((listen.sound, listen.mic), (false, true));
    }

    #[test]
    fn with_everything_off_nothing_is_held_and_no_bit_is_set() {
        let mut sources = PassiveSources::default();
        for tick in 0..3 {
            let seen = sources.sample(ModuleSet::EMPTY, None, 1_000 * tick, 2_000 * tick as u64);
            assert_eq!(seen.signals, PassiveReason::NONE);
            assert_eq!(seen.last_gamepad_ms, None);
            assert!(seen.audible_others.is_empty());
            assert!(!sources.audio_is_open(), "COM is held for nothing");
        }
    }

    #[test]
    fn what_is_off_sets_no_bit_whatever_the_machine_does() {
        // On a machine with audio, each of the four combinations: the bit of
        // a module that is off is never there, and one that is on may be.
        let mut sources = PassiveSources::default();
        for (sound, mic) in [(false, false), (true, false), (false, true), (true, true)] {
            let on = ModuleSet::EMPTY
                .with(ModuleId::Sound, sound)
                .with(ModuleId::Microphone, mic);
            for tick in 0..3_u64 {
                let seen = sources.sample(on, None, 0, 2_000 * tick);
                assert!(sound || !seen.signals.contains(PassiveReason::AUDIO));
                assert!(mic || !seen.signals.contains(PassiveReason::MIC));
                assert!(mic || !seen.signals.contains(PassiveReason::CALL_ELSEWHERE));
                assert!(sound || seen.audible_others.is_empty());
            }
        }
    }
}
