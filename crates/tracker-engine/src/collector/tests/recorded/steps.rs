//! The steps of a random day. What a step was meant to show is noted only if
//! the collector's answer shows it ([`Day::saw_if`]).

use tracker_base::live::LiveSnapshot;
use tracker_base::model::{AudioSource, AwayReason, Clock, State, SystemEventKind, WindowInfo};
use tracker_browser::hub::{BrowserEventKind, ConnId};
use tracker_browser::protocol::{AudibleTab, ExtMessage};

use super::super::{source, window};
use super::day::Day;

/// Address and title of the tabs.
const TABS: &[(&str, &str)] = &[
    (
        "https://www.youtube.com/watch?v=film&t=10s",
        "Film - YouTube",
    ),
    (
        "https://music.youtube.com/watch?v=song",
        "Song - YouTube Music",
    ),
    (
        "https://github.com/rust-lang/rust?tab=readme#top",
        "rust-lang/rust",
    ),
    ("https://mail.example.co.uk/inbox?utm_source=x", "(3) Inbox"),
    ("https://news.example.com/a?id=7", "News"),
    ("chrome://settings/", "Settings"),
    ("not an address", "Odd page"),
];

/// Two Chrome profiles and Edge.
const CONNS: &[ConnId] = &[1, 2, 3];

/// A tab with a silent video.
fn video_tab(conn: ConnId, (url, title): (&str, &str)) -> AudibleTab {
    AudibleTab {
        window_id: 1,
        tab_id: tab_id(conn, url),
        url: url.into(),
        title: title.into(),
        audible: false,
        video: true,
        genre: None,
    }
}

/// A title only incognito and unconfirmed windows have; never stored.
const SECRET: &str = "Secret page";

const WINDOWS: &[(&str, &str)] = &[
    ("code.exe", "a.rs - Code"),
    ("code.exe", "b.rs - Code"),
    ("code.exe", ""),
    ("slack.exe", "Chat"),
    ("vlc.exe", "Film"),
    ("spotify.exe", "Song"),
    ("aion2.exe", "Game"),
    ("aion2.exe", "Game"),
    ("", ""), // the desktop
];

/// Around the limits of the gap and clock rules (SPEC §2.3), in ms.
const GAP_LIMITS: [u64; 6] = [2999, 3000, 3001, 59_999, 60_000, 60_001];
const CLOCK_LIMITS: [u64; 3] = [4999, 5000, 5001];

fn exe_of(conn: ConnId) -> &'static str {
    if conn == 3 {
        "msedge.exe"
    } else {
        "chrome.exe"
    }
}

fn browser_window(conn: ConnId, title: &str) -> WindowInfo {
    let mut w = window(exe_of(conn), &format!("{title} - Browser"));
    w.chromium_frame = true;
    w
}

fn tab_id(conn: ConnId, url: &str) -> i64 {
    let index = TABS.iter().position(|t| t.0 == url).expect("a known tab");
    i64::try_from(conn).expect("id") * 100 + i64::try_from(index).expect("index")
}

impl Day {
    pub fn run(&mut self) {
        let steps = self.rng.range(30, 60);
        let cap_at = self.short_cap.then(|| self.rng.range(5, steps - 1));
        self.work();
        for step in 0..steps {
            if self.away.reason().is_some() && self.rng.chance(60) {
                self.come_back();
            }
            if cap_at == Some(step) {
                self.reach_the_cap();
            }
            self.step();
        }
        if self.rng.chance(10) {
            self.event(SystemEventKind::EndSession);
            self.ticks(3, false);
            self.note("end session");
        }
    }

    fn step(&mut self) {
        match self.rng.range(0, 99) {
            0..=15 => self.work(),
            16..=34 => self.browse(),
            35..=49 => self.idle(),
            50..=55 => self.tabs_play(),
            56..=61 => self.apps_play(),
            62..=67 => self.go_away(),
            68..=71 => self.sleep(),
            72..=77 => self.gap(),
            78..=82 => self.clock_change(),
            83..=86 => self.pause_tracking(),
            87..=90 => self.late_sample(),
            91..=92 => self.stray_event(),
            93..=95 => self.lose_connection(),
            96 => self.flush(),
            _ => {
                let ms = self.rng.range(1, 999);
                self.clock.advance(ms);
            }
        }
    }

    fn ticks(&mut self, n: u64, input: bool) {
        for _ in 0..n {
            self.tick(input);
        }
    }

    /// In half of the cases: some time without input, so that the next step
    /// meets pending time.
    fn maybe_rest(&mut self) {
        if self.rng.chance(50) {
            let n = self.rng.range(12, 100);
            self.ticks(n, false);
        }
    }

    // ---- Windows and input -------------------------------------------------

    fn app_window(&mut self) -> Option<WindowInfo> {
        let &(exe, title) = self.rng.pick(WINDOWS);
        let mut w = window(exe, title);
        w.description = (exe == "code.exe").then(|| "Visual Studio Code".into());
        (!exe.is_empty()).then_some(w)
    }

    fn work(&mut self) {
        self.senses.window = self.app_window();
        for _ in 0..self.rng.range(1, 30) {
            let input = self.rng.chance(80);
            self.tick(input);
        }
        if self.rng.chance(15) {
            self.play_with_gamepad();
        }
        self.note("work");
    }

    /// Input from the gamepad only, often for longer than any threshold.
    fn play_with_gamepad(&mut self) {
        let n = self.rng.range(20, 250);
        for _ in 0..n {
            self.senses.last_gamepad_ms = Some(self.clock.now_ms());
            self.tick(false);
        }
        let active = n > 180 && self.state() == Some(State::Active);
        self.saw_if(active, "input: gamepad");
    }

    fn random_signals(&mut self) {
        self.senses.audio = self.rng.chance(30);
        self.senses.fullscreen = self.rng.chance(25);
        self.senses.mic = self.rng.chance(20);
        if self.rng.chance(30) {
            let playing = self.rng.chance(50);
            self.set_video(playing);
        }
    }

    /// No input for a while: below, around or far over the threshold. The
    /// window and the signals may change on the way.
    fn idle(&mut self) {
        if self.rng.chance(50) {
            self.senses.window = self.app_window();
        }
        self.random_signals();
        self.tick(true);
        for _ in 0..self.rng.range(15, 320) {
            match self.rng.range(0, 199) {
                0..=2 => self.random_signals(),
                3 => self.senses.window = self.app_window(),
                4 => self.senses.last_synthetic_ms = Some(self.clock.now_ms()),
                _ => {}
            }
            self.tick(false);
        }
        self.note_ignored_signals();
        if self.rng.chance(60) {
            self.input_again();
        }
        self.note("idle");
    }

    /// Sound that doesn't count: in a game, or where the policy allows none.
    fn note_ignored_signals(&mut self) {
        let afk = self.state() == Some(State::Afk) && self.senses.audio;
        let app = self.senses.window.as_ref().map(|w| w.exe_name.clone());
        let app = app.as_deref();
        self.saw_if(
            afk && app == Some("aion2.exe"),
            "passive: a game with sound is AFK",
        );
        self.saw_if(
            afk && app == Some("slack.exe"),
            "passive: a policy that allows nothing",
        );
    }

    /// Input, a little before the next heartbeat.
    fn input_again(&mut self) {
        let was_pending = self.is_pending();
        let before = i64::try_from(self.rng.range(0, 900)).expect("ms");
        self.senses.last_input_ms = self.clock.now_ms() - before;
        self.tick(false);
        let kept = was_pending && self.state() == Some(State::Active) && !self.is_pending();
        self.saw_if(kept, "pending: input before the threshold keeps it active");
    }

    /// A call without input for longer than the cap of 1 h.
    fn reach_the_cap(&mut self) {
        self.come_back();
        self.senses.window = self.app_window();
        self.senses.mic = true;
        self.tick(true);
        self.ticks(1800, false);
        let passive = self.state() == Some(State::Passive);
        self.ticks(1850, false);
        let ended = passive && self.state() == Some(State::Afk);
        self.saw_if(ended, "passive: the cap ends it while the signal goes on");
        self.senses.mic = false;
        self.note("cap");
    }

    // ---- Browser -----------------------------------------------------------

    fn connect(&mut self, conn: ConnId) {
        if !self.conns.insert(conn) {
            return;
        }
        let browser = if conn == 3 { "edge" } else { "chrome" };
        self.browser(conn, BrowserEventKind::Connected);
        self.message(
            conn,
            ExtMessage::Hello {
                browser: browser.into(),
                ext_version: "0.5.0".into(),
                incognito_allowed: Some(true),
            },
        );
        let two = self.conns.contains(&1) && self.conns.contains(&2);
        self.saw_if(two, "browser: two profiles at once");
    }

    fn lose_connection(&mut self) {
        let conn = *self.rng.pick(CONNS);
        if self.conns.remove(&conn) {
            self.browser(conn, BrowserEventKind::Disconnected);
            self.saw("browser: connection lost");
            self.ticks(3, true);
            self.note("connection lost");
        }
    }

    /// The extension reports a random tab; returns its title.
    fn report_tab(&mut self, conn: ConnId) -> &'static str {
        let &(url, title) = self.rng.pick(TABS);
        let audible = self.rng.chance(20);
        self.message(
            conn,
            ExtMessage::Tab {
                ts: self.clock.now_ms(),
                window_id: 1,
                tab_id: tab_id(conn, url),
                url: url.into(),
                title: title.into(),
                audible,
                genre: None,
            },
        );
        title
    }

    fn browse(&mut self) {
        let conn = *self.rng.pick(CONNS);
        if self.rng.chance(85) {
            self.connect(conn);
        }
        if self.conns.contains(&conn) {
            self.browse_connected(conn);
        } else {
            let alone = !self.conns.iter().any(|&c| exe_of(c) == exe_of(conn));
            self.senses.window = Some(browser_window(conn, SECRET));
            self.saw_if(alone, "browser: no extension connected");
        }
        let n = self.rng.range(1, 30);
        self.ticks(n, true);
        self.note("browse");
    }

    fn browse_connected(&mut self, conn: ConnId) {
        match self.rng.range(0, 99) {
            0..=4 => self.film_stops(conn),
            5..=54 => {
                let title = self.report_tab(conn);
                self.senses.window = Some(browser_window(conn, title));
            }
            55..=64 => self.fresh_tab(conn),
            65..=71 => self.open_popup(conn),
            72..=83 => self.incognito(conn),
            84..=93 => self.disowned(conn),
            _ => self.dialog(conn),
        }
    }

    /// Whether what is in front belongs to a site.
    fn has_site(&self) -> bool {
        let current = self.snapshot().current;
        current.is_some_and(|c| c.key.site_id.is_some())
    }

    /// The window's title never matches the tab: trusted for 2 s only.
    fn fresh_tab(&mut self, conn: ConnId) {
        self.report_tab(conn);
        self.senses.window = Some(browser_window(conn, SECRET));
        self.tick(true);
        let fresh = self.has_site();
        self.ticks(3, true);
        let stale = !self.has_site();
        self.saw_if(fresh && stale, "browser: tab trusted while fresh, then not");
    }

    fn open_popup(&mut self, conn: ConnId) {
        self.report_tab(conn);
        self.senses.window = Some(browser_window(conn, SECRET));
        for _ in 0..self.rng.range(3, 8) {
            self.message(conn, ExtMessage::GetStatus { url: None });
            self.tick(true);
        }
        let trusted = self.has_site();
        self.saw_if(trusted, "browser: tab trusted while the popup is open");
    }

    fn incognito(&mut self, conn: ConnId) {
        self.senses.window = Some(browser_window(conn, SECRET));
        let late = self.rng.chance(40);
        if late {
            let n = self.rng.range(1, 3);
            self.ticks(n, true);
        }
        let ts = self.clock.now_ms();
        self.message(conn, ExtMessage::Incognito { ts });
        self.tick(true);
        let private = self.snapshot().current.is_some_and(|c| c.key.private);
        self.saw_if(late && private, "browser: incognito reported late");
    }

    /// The window of a profile without the extension.
    fn disowned(&mut self, conn: ConnId) {
        let ts = self.clock.now_ms();
        for other in self.conns.clone() {
            self.message(other, ExtMessage::FocusNone { ts });
        }
        self.senses.window = Some(browser_window(conn, SECRET));
        self.tick(true);
        let current = self.snapshot().current.map(|c| c.key);
        let unknown = current.is_some_and(|k| {
            k.app_id.is_some() && !k.private && k.title_id.is_none() && k.site_id.is_none()
        });
        self.saw_if(unknown, "browser: window no extension owns");
    }

    /// A native dialog of a browser whose last word was "incognito".
    fn dialog(&mut self, conn: ConnId) {
        let ts = self.clock.now_ms();
        self.message(conn, ExtMessage::Incognito { ts });
        let mut w = browser_window(conn, SECRET);
        w.chromium_frame = false;
        self.senses.window = Some(w);
        self.tick(true);
        let current = self.snapshot().current.map(|c| c.key);
        let open = current.is_some_and(|k| k.app_id.is_some() && !k.private);
        self.saw_if(open, "browser: dialog");
    }

    // ---- Sound and video ---------------------------------------------------

    /// Starts or stops a video.
    fn set_video(&mut self, playing: bool) {
        let conn = *self.rng.pick(CONNS);
        self.connect(conn);
        self.message(conn, ExtMessage::Video { playing });
        // Which tab it is: any of them, so the one in front among them.
        let tabs = if playing {
            TABS.iter().map(|&t| video_tab(conn, t)).collect()
        } else {
            Vec::new()
        };
        self.message(conn, ExtMessage::Audible { tabs });
    }

    /// The video of the tab in front is watched past the threshold, then
    /// stops: idle time stays passive for a few seconds more.
    fn film_stops(&mut self, conn: ConnId) {
        let title = self.report_tab(conn);
        self.senses.window = Some(browser_window(conn, title));
        (self.senses.audio, self.senses.fullscreen, self.senses.mic) = (false, false, false);
        let tab = TABS.iter().find(|t| t.1 == title).expect("a known tab");
        let tabs = vec![video_tab(conn, *tab)];
        self.message(conn, ExtMessage::Video { playing: true });
        self.message(conn, ExtMessage::Audible { tabs });
        self.tick(true);
        self.ticks(310, false);
        let watched = self.state() == Some(State::Passive);
        self.message(conn, ExtMessage::Video { playing: false });
        self.message(conn, ExtMessage::Audible { tabs: Vec::new() });
        self.tick(false);
        let held = watched && self.state() == Some(State::Passive);
        self.ticks(7, false);
        let over = self.state() == Some(State::Afk);
        self.saw_if(
            held && over,
            "passive: a video that just stopped still counts",
        );
    }

    /// The tabs of one browser that play.
    fn tabs_play(&mut self) {
        let conn = *self.rng.pick(CONNS);
        self.connect(conn);
        let mut tabs = Vec::new();
        for &(url, title) in TABS {
            if !self.rng.chance(25) {
                continue;
            }
            let audible = self.rng.chance(60);
            tabs.push(AudibleTab {
                window_id: 1,
                tab_id: tab_id(conn, url),
                url: url.into(),
                title: title.into(),
                audible,
                video: !audible || self.rng.chance(40),
                genre: None,
            });
        }
        self.message(conn, ExtMessage::Audible { tabs });
        self.listen("tabs play");
    }

    /// The other apps that can be heard.
    fn apps_play(&mut self) {
        let mut game = source("aion2.exe", &[(1, 1, 90, "Game")]);
        game.focused = true;
        let all = [
            source("vlc.exe", &[(8, 2, 10, "Playlist"), (9, 2, 50, "Film")]),
            source("vlc.exe", &[(9, 1, 50, "Film")]),
            source("spotify.exe", &[(7, 2, 50, "Song")]),
            source("radio.exe", &[]),
            source("chrome.exe", &[(6, 2, 50, SECRET)]),
            game,
        ];
        let mut heard: Vec<AudioSource> = Vec::new();
        for app in all {
            if self.rng.chance(30) {
                heard.push(app);
            }
        }
        self.senses.others = heard.into();
        self.listen("apps play");
    }

    fn listen(&mut self, step: &str) {
        for _ in 0..self.rng.range(5, 40) {
            let input = self.rng.chance(70);
            self.tick(input);
        }
        let s = self.snapshot();
        let at_end = |v: &[(i64, i64)]| v.last().is_some_and(|l| l.1 == s.now_ms);
        let both = at_end(&s.bg_watch) && at_end(&s.bg_audio);
        self.saw_if(both, "background: both layers at once");
        self.note(step);
    }

    // ---- Away --------------------------------------------------------------

    fn come_back(&mut self) {
        for kind in [
            SystemEventKind::Resume,
            SystemEventKind::Connect,
            SystemEventKind::Unlock,
        ] {
            if self.away.reason().is_some() {
                self.event(kind);
            }
        }
        self.settle_in();
        self.note("back");
    }

    /// After coming back: input at once, or none for a while. Coming back
    /// itself counts as input.
    fn settle_in(&mut self) {
        if self.rng.chance(60) {
            self.ticks(3, true);
            return;
        }
        let n = self.rng.range(1, 250);
        for _ in 0..n {
            self.tick(false);
            let idle_ms = self.clock.now_ms() - self.senses.last_input_ms;
            let gamepad = self.senses.last_gamepad_ms.is_some();
            let active = self.state() == Some(State::Active);
            self.saw_if(
                idle_ms > 600_000 && !gamepad && active,
                "away: coming back counts as input",
            );
        }
    }

    /// Goes away, noting whether time was pending.
    fn leave(&mut self, kind: SystemEventKind) {
        let pending = self.is_pending();
        self.event(kind);
        self.saw_if(pending, "pending: ended by going away");
    }

    fn go_away(&mut self) {
        let (leave, back) = if self.rng.chance(60) {
            (SystemEventKind::Lock, SystemEventKind::Unlock)
        } else {
            (SystemEventKind::Disconnect, SystemEventKind::Connect)
        };
        self.maybe_rest();
        self.leave(leave);
        if self.rng.chance(70) {
            let n = self.rng.range(1, 60);
            self.ticks(n, false);
            let away = self.state() == Some(State::Away);
            self.saw_if(away, "away: heartbeats while away");
        } else {
            let ms = self.rng.range(1, 3_600_000);
            self.clock.advance(ms);
        }
        self.event(back);
        self.settle_in();
        self.note("away");
    }

    fn sleep(&mut self) {
        let locked = self.rng.chance(50);
        if locked {
            self.leave(SystemEventKind::Lock);
            self.ticks(2, false);
        }
        self.leave(SystemEventKind::Suspend);
        let ms = self.rng.range(10_000, 8 * 3_600_000);
        if self.rng.chance(40) {
            self.clock.jump_wall(i64::try_from(ms).expect("ms"));
            self.saw("away: sleep the monotonic clock did not count");
        } else {
            self.clock.advance(ms);
        }
        self.event(SystemEventKind::Resume);
        if locked {
            self.ticks(3, false);
            let still = self.away.reason() == Some(AwayReason::Lock);
            self.saw_if(still, "away: sleep while locked");
            self.event(SystemEventKind::Unlock);
        }
        self.settle_in();
        self.note("sleep");
    }

    /// An event nobody expects, such as a second lock; nothing undoes it
    /// before a later step.
    fn stray_event(&mut self) {
        let kind = *self.rng.pick(&[
            SystemEventKind::Lock,
            SystemEventKind::Unlock,
            SystemEventKind::Suspend,
            SystemEventKind::Resume,
            SystemEventKind::Disconnect,
            SystemEventKind::Connect,
        ]);
        self.event(kind);
        self.ticks(4, false);
        self.note("stray event");
    }

    // ---- Time --------------------------------------------------------------

    /// No heartbeats for a while, without any event.
    fn gap(&mut self) {
        self.maybe_rest();
        self.tick(false);
        let run = |s: &LiveSnapshot| s.current.map(|c| (c.key, c.since_ms));
        let (pending, before) = (self.is_pending(), run(&self.snapshot()));
        let (from, to) = *self
            .rng
            .pick(&[(500, 2900), (3100, 59_000), (61_000, 900_000)]);
        let ms = if self.rng.chance(30) {
            *self.rng.pick(&GAP_LIMITS)
        } else {
            self.rng.range(from, to)
        };
        self.clock.advance(ms);
        self.tick(false);
        let went_on = before.is_some() && before == run(&self.snapshot());
        if self.away.reason().is_none() {
            self.saw_if(ms <= 3000 && went_on, "gap: up to 3 s, merged");
            self.saw_if(
                (3001..60_000).contains(&ms) && !went_on,
                "gap: 3 to 60 s, split",
            );
            self.saw_if(ms > 3000 && pending, "pending: ended by a gap");
        }
        self.ticks(2, true);
        self.note("gap");
    }

    fn clock_change(&mut self) {
        self.maybe_rest();
        let pending = self.is_pending();
        let back = self.rng.chance(50);
        let ms = match self.rng.range(0, 9) {
            0..=2 => self.rng.range(1, 5000),
            3..=4 => *self.rng.pick(&CLOCK_LIMITS),
            _ if back => self.rng.range(5001, 300_000),
            _ => self.rng.range(5001, 7_200_000),
        };
        let small = ms <= 5000;
        let ms = i64::try_from(ms).expect("ms");
        self.clock.jump_wall(if back { -ms } else { ms });
        let before = self.snapshot().now_ms;
        self.tick(false);
        let stuck = self.snapshot().now_ms == before;
        self.saw_if(small, "clock: corrected by up to 5 s");
        self.saw_if(!small && !back, "clock: jump forward");
        self.saw_if(
            !small && back && stuck,
            "clock: jump back, samples dropped until it catches up",
        );
        self.saw_if(!small && pending, "pending: ended by a clock jump");
        let n = self.rng.range(1, 400);
        self.ticks(n, true);
        self.note("clock change");
    }

    /// A sample taken before an event or a pause, but handled after it.
    fn late_sample(&mut self) {
        let late = self.heartbeat();
        let ms = self.rng.range(1, 900);
        self.clock.advance(ms);
        let lock = self.rng.chance(50);
        if lock {
            self.leave(SystemEventKind::Lock);
        } else {
            self.pause();
            self.resume();
        }
        let before = self.snapshot();
        self.deliver(&late);
        let dropped = before == self.snapshot();
        self.saw_if(dropped, "late: sample from before an event dropped");
        self.clock.advance(1000);
        if lock {
            self.event(SystemEventKind::Unlock);
        }
        self.ticks(2, true);
        self.note("late sample");
    }

    fn pause_tracking(&mut self) {
        self.maybe_rest();
        let pending = self.is_pending();
        self.pause();
        self.saw_if(pending, "pending: ended by a pause");
        let before = self.snapshot();
        let n = self.rng.range(1, 60);
        self.ticks(n, true);
        self.saw_if(before == self.snapshot(), "pause: nothing recorded");
        self.happens_while_paused();
        self.ticks(2, false);
        let locked = self.away.reason() == Some(AwayReason::Lock);
        self.resume();
        self.saw_if(locked, "pause: resumed while locked");
        self.settle_in();
        self.note("pause");
    }

    fn happens_while_paused(&mut self) {
        if self.rng.chance(40) {
            let kind = *self.rng.pick(&[
                SystemEventKind::Lock,
                SystemEventKind::Lock,
                SystemEventKind::Unlock,
            ]);
            self.event(kind);
            self.saw("pause: system event while paused");
        }
        if self.rng.chance(30) {
            self.connect(1);
            self.report_tab(1);
        }
        if self.rng.chance(20) {
            self.clock.jump_wall(-20_000);
            self.saw("pause: clock jump while paused");
        }
    }
}
