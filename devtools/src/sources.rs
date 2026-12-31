//! What each Win32 source costs alone (`pnpm perf sources`, task R.15.1): time
//! of one call, and a process that samples only the chosen sources, so that
//! its memory and CPU can be read from outside.

use std::hint::black_box;
use std::sync::Arc;
use std::time::{Duration, Instant};

use tracker_base::model::{Clock, SystemClock, SystemEventKind, WindowInfo};
use tracker_base::source::SystemEventSink;
use tracker_signals::gamepad::Gamepads;
use tracker_signals::input::PhysicalInput;
use tracker_win::audio::{AudioSource, Listen};
use tracker_win::background::BackgroundSource;
use tracker_win::events::SystemEventsThread;
use tracker_win::fullscreen::is_fullscreen;
use tracker_win::gamepad::XInput;
use tracker_win::{ForegroundWindowSource, last_input};

/// The names of the sources, as given on the command line.
pub const NAMES: [&str; 8] = [
    "window",
    "input",
    "sound",
    "microphone",
    "background",
    "fullscreen",
    "gamepad",
    "events",
];

/// Takes the system events and drops them.
struct NoSink;

impl SystemEventSink for NoSink {
    fn now_ms(&self) -> i64 {
        SystemClock::new().now_ms()
    }

    fn send(&self, _: SystemEventKind) -> bool {
        true
    }

    fn flush(&self, _: Duration) -> bool {
        true
    }
}

/// The events thread, if asked for: it costs by the input it gets (Raw
/// Input), not by the tick.
fn events_thread(names: &[String]) -> Option<SystemEventsThread> {
    let wanted = names.iter().any(|n| n == "events");
    let input = Arc::new(PhysicalInput::new());
    wanted.then(|| SystemEventsThread::spawn(NoSink, input).ok())?
}

/// Samples only the sources that were asked for, like `Win32HeartbeatSource`
/// does for all of them. Sound, microphone and background share one read of
/// the audio sessions, as they do in the app.
pub struct Probe {
    on: Vec<String>,
    window: ForegroundWindowSource,
    audio: AudioSource,
    background: BackgroundSource,
    gamepads: Gamepads,
    clock: SystemClock,
    _events: Option<SystemEventsThread>,
}

impl Probe {
    /// `None` if a name is not in [`NAMES`].
    pub fn new(names: &[String]) -> Option<Self> {
        names
            .iter()
            .all(|n| NAMES.contains(&n.as_str()))
            .then(|| Self {
                on: names.to_vec(),
                window: ForegroundWindowSource::new(),
                audio: AudioSource::default(),
                background: BackgroundSource::default(),
                gamepads: Gamepads::default(),
                clock: SystemClock::new(),
                _events: events_thread(names),
            })
    }

    fn has(&self, name: &str) -> bool {
        self.on.iter().any(|n| n == name)
    }

    /// One tick, `tick` seconds ahead of the clock: for ticks run at once, so
    /// that the sources refresh as they would.
    pub fn sample(&mut self, tick: u64) {
        let (ts_ms, mono_ms) = (self.clock.now_ms(), self.clock.mono_ms() + tick * 1000);
        let window = ["window", "sound", "background", "fullscreen"]
            .iter()
            .any(|n| self.has(n))
            .then(|| self.window.sample())
            .flatten();
        if self.has("input") {
            black_box(last_input(ts_ms).ok());
        }
        self.sample_audio(window.as_ref(), mono_ms);
        if self.has("fullscreen") {
            black_box(window.as_ref().is_some_and(is_fullscreen));
        }
        if self.has("gamepad") {
            black_box(self.gamepads.poll(&mut XInput, ts_ms, mono_ms));
        }
    }

    fn sample_audio(&mut self, window: Option<&WindowInfo>, mono_ms: u64) {
        if !(self.has("sound") || self.has("microphone") || self.has("background")) {
            return;
        }
        let (sound, mic, background) = (
            self.has("sound"),
            self.has("microphone"),
            self.has("background"),
        );
        let listen = Listen {
            sound: sound || background,
            mic,
        };
        let Some(audio) = self.audio.update(mono_ms, listen) else {
            return;
        };
        if sound {
            black_box(window.is_some_and(|w| audio.is_audible(w, mono_ms)));
        }
        if mic {
            black_box(audio.mic_active());
        }
        if background {
            black_box(self.background.sample(audio, window, mono_ms));
        }
    }
}

/// The mean and the longest time of one tick with only `names` on, over
/// `runs` ticks. The mean is what the CPU pays: the audio sessions are listed
/// only every second tick, so the median would show either cost.
pub fn tick_cost(names: &[String], runs: u64) -> Option<(Duration, Duration)> {
    let mut probe = Probe::new(names)?;
    let times: Vec<Duration> = (0..runs)
        .map(|i| {
            let start = Instant::now();
            probe.sample(i);
            start.elapsed()
        })
        .collect();
    let total: Duration = times.iter().sum();
    let mean = total.checked_div(u32::try_from(runs).ok()?)?;
    Some((mean, times.into_iter().max()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn an_unknown_source_is_refused() {
        assert!(Probe::new(&names(&["window", "radar"])).is_none());
    }

    #[test]
    fn every_source_can_be_sampled() {
        let mut probe = Probe::new(&names(&NAMES)).expect("known names");
        probe.sample(0);
    }
}
