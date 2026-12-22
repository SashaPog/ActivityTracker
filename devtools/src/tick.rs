//! What one tick costs: the collector on a made-up working day, and the
//! Win32 sampler on this PC (`pnpm perf`). Prints times only.

use std::sync::Arc;
use std::time::{Duration, Instant};

use rusqlite::Connection;
use tracker_base::model::{AudioSource, Heartbeat, PassiveReason, Rect, SideWindow, WindowInfo};
use tracker_base::modules::ModuleSet;
use tracker_base::stage::Stage;
use tracker_browser::hub::{BrowserEvent, BrowserEventKind, ConnId};
use tracker_browser::protocol::ExtMessage;
use tracker_browser::stage::{BrowserStage, SharedTabs, VideoStage};
use tracker_engine::collector::{Collector, Config};
use tracker_signals::background::Background;
use tracker_store::Result;

const T0: i64 = 1_765_000_000_000;
/// Eight hours, one tick a second.
const TICKS: i64 = 8 * 3600;
const EXES: [&str; 4] = ["code.exe", "chrome.exe", "chat.exe", "game.exe"];
const CONN: ConnId = 1;

/// What is in front at second `s`: another app every 40 s, another title
/// every 15 s.
fn window(s: i64) -> WindowInfo {
    let app = s / 40 % EXES.len() as i64;
    let exe = EXES.get(app as usize).copied().unwrap_or_default();
    WindowInfo {
        hwnd: app as isize + 1,
        pid: app as u32 + 1,
        exe_name: exe.into(),
        exe_path: format!(r"C:\apps\{exe}"),
        title: format!("Window {}", s / 15 % 200),
        chromium_frame: exe == "chrome.exe",
        monitor: 1,
        rect: Rect::default(),
        description: None,
    }
}

/// Music in the background, with a window on the second monitor.
fn background() -> Arc<[AudioSource]> {
    Arc::from([AudioSource {
        exe_name: "music.exe".into(),
        exe_path: r"C:\apps\music.exe".into(),
        description: None,
        focused: false,
        windows: vec![SideWindow {
            hwnd: 99,
            monitor: 2,
            area: 500_000,
            title: "Music".into(),
        }],
    }])
}

/// Input every 5 s, but none in the last 10 minutes of each hour.
fn last_input_s(s: i64) -> i64 {
    let hour = s / 3600 * 3600;
    (s / 5 * 5).min(hour + 3000)
}

fn heartbeat(s: i64, others: &Arc<[AudioSource]>) -> Heartbeat {
    Heartbeat {
        ts_ms: T0 + s * 1000,
        mono_ms: s as u64 * 1000,
        window: Some(window(s)),
        last_input_ms: T0 + last_input_s(s) * 1000,
        last_gamepad_ms: None,
        last_synthetic_ms: None,
        signals: if s / 600 % 2 == 1 {
            PassiveReason::AUDIO
        } else {
            PassiveReason::NONE
        },
        modules: ModuleSet::all(),
        audible_others: Arc::clone(others),
    }
}

fn browser(s: i64, msg: ExtMessage) -> BrowserEvent {
    BrowserEvent {
        conn: CONN,
        received_ms: T0 + s * 1000,
        kind: BrowserEventKind::Message(msg),
    }
}

/// The tab the browser reports when it comes to the front.
fn tab(s: i64) -> ExtMessage {
    ExtMessage::Tab {
        ts: T0 + s * 1000,
        window_id: 1,
        tab_id: s / 160 % 20,
        url: format!("https://site{}.example/page", s / 160 % 20),
        title: format!("Window {}", s / 15 % 200),
        audible: false,
        genre: None,
    }
}

/// The average time of one collector tick over the day, database writes in
/// memory and the live snapshot included.
pub fn collector_tick() -> Result<Duration> {
    let others = background();
    let tabs = SharedTabs::default();
    let stages: Vec<Box<dyn Stage>> = vec![
        Box::new(BrowserStage::new(tabs.clone())),
        Box::new(VideoStage::new(tabs.clone())),
        Box::<Background>::default(),
    ];
    let mut collector: Collector<Connection> =
        Collector::new(tracker_store::open_in_memory()?, stages, Config::default());
    tabs.on_event(&BrowserEvent {
        conn: CONN,
        received_ms: T0,
        kind: BrowserEventKind::Connected,
    });
    let hello = ExtMessage::Hello {
        browser: "chrome".into(),
        ext_version: "0.5.0".into(),
        incognito_allowed: None,
    };
    tabs.on_event(&browser(0, hello));
    let beats: Vec<Heartbeat> = (0..TICKS).map(|s| heartbeat(s, &others)).collect();

    let start = Instant::now();
    for (s, hb) in (0..).zip(&beats) {
        if s % 160 == 40 {
            tabs.on_event(&browser(s, tab(s)));
        }
        collector.on_heartbeat(hb)?;
        std::hint::black_box(collector.live_snapshot());
    }
    collector.flush()?;
    Ok(start.elapsed() / TICKS as u32)
}

/// The time of one Win32 sample, `runs` of them in a row.
#[cfg(windows)]
pub fn samples(runs: u64) -> Vec<Duration> {
    use tracker_base::model::{Clock, SystemClock};
    use tracker_base::source::HeartbeatSource;
    use tracker_win::Win32HeartbeatSource;

    let clock = SystemClock::new();
    let mut source = Win32HeartbeatSource::new();
    (0..runs)
        .map(|i| {
            // A second apart for the sampler, so it refreshes what it would.
            let (now, mono) = (clock.now_ms(), clock.mono_ms() + i * 1000);
            let start = Instant::now();
            std::hint::black_box(source.sample(now, mono));
            start.elapsed()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_day_has_every_kind_of_tick() {
        assert_ne!(window(0).exe_name, window(40).exe_name);
        assert_ne!(window(0).title, window(15).title);
        assert_eq!(last_input_s(3599), 3000, "idle at the end of the hour");
        assert!(collector_tick().expect("a day") > Duration::ZERO);
    }
}
