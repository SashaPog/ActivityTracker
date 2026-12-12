//! Core data model: heartbeats from the sampler, segment keys and segments
//! produced by the collector, and the [`Clock`] abstraction (SPEC §1, §2.1, §3).
//!
//! Everything here is plain data and platform-neutral.

use std::sync::Arc;
use std::sync::atomic::{AtomicI64, AtomicU64, Ordering};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use crate::error::{Error, Result};

/// One heartbeat covers `[ts_ms, ts_ms + HEARTBEAT_MS)` (SPEC §3.1).
pub const HEARTBEAT_MS: i64 = 1000;

// ---------------------------------------------------------------------------
// Ids
// ---------------------------------------------------------------------------

macro_rules! id_type {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name(pub i64);
    };
}

id_type!(
    /// Row id in `apps`.
    AppId
);
id_type!(
    /// Row id in `titles`.
    TitleId
);
id_type!(
    /// Row id in `urls`.
    UrlId
);
id_type!(
    /// Row id in `sites`.
    SiteId
);
id_type!(
    /// Row id in `aliases`.
    AliasId
);
id_type!(
    /// Row id in `categories`.
    CategoryId
);
id_type!(
    /// Row id in `segments`.
    SegmentId
);

// ---------------------------------------------------------------------------
// Heartbeat (SPEC §2.1)
// ---------------------------------------------------------------------------

/// Screen rectangle in physical pixels.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

/// The focused top-level window, as seen by the sampler.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowInfo {
    pub hwnd: isize,
    pub pid: u32,
    /// Lowercase file name, e.g. `chrome.exe`.
    pub exe_name: String,
    pub exe_path: String,
    pub title: String,
    /// The window's class is a Chromium frame (`Chrome_WidgetWin_1`): a
    /// browser window, its popup or bubble. A browser's native dialogs
    /// (folder picker, Save as, print: `#32770`) are not, so they are never
    /// private time (task 4.9.1, SPEC §7.4).
    pub chromium_frame: bool,
    pub monitor: isize,
    pub rect: Rect,
    /// The exe's FileDescription, shown as the app's name; shared from the
    /// per-process cache.
    pub description: Option<Arc<str>>,
}

/// An audible process family (input to the background layers, SPEC §3.3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AudioSource {
    /// Lowercase file name.
    pub exe_name: String,
    pub exe_path: String,
    pub description: Option<Arc<str>>,
    /// It is the family in front: its sound is the main layer's. Listed
    /// because another tab of a browser in front may be what plays.
    pub focused: bool,
    /// Its windows that can be seen (not minimized, not covered), the one in
    /// front included.
    pub windows: Vec<SideWindow>,
}

/// A visible top-level window of an [`AudioSource`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SideWindow {
    pub hwnd: isize,
    pub monitor: isize,
    /// Its size in px².
    pub area: i64,
    pub title: String,
}

/// One 1 Hz sample of everything the sources report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Heartbeat {
    /// Wall clock, UTC epoch ms.
    pub ts_ms: i64,
    /// Monotonic ms, for gap detection.
    pub mono_ms: u64,
    /// `None`: no foreground window, the desktop, or a minimized window.
    pub window: Option<WindowInfo>,
    /// Wall-clock time of the last keyboard/mouse input.
    pub last_input_ms: i64,
    pub last_gamepad_ms: Option<i64>,
    /// Diagnostic only, never used for state: the latest synthetic
    /// keyboard/mouse input (SPEC §2.2.1).
    pub last_synthetic_ms: Option<i64>,
    /// The focused process family plays audible audio (SPEC §2.4).
    pub audio_focused: bool,
    pub fullscreen: bool,
    pub mic_active: bool,
    /// Every audible family; shared, as it changes rarely.
    pub audible_others: Arc<[AudioSource]>,
}

impl Heartbeat {
    /// Latest input of any kind: `max(last_input_ms, last_gamepad_ms)` (SPEC §4.3).
    pub fn input_ms(&self) -> i64 {
        self.last_gamepad_ms
            .map_or(self.last_input_ms, |g| g.max(self.last_input_ms))
    }
}

// ---------------------------------------------------------------------------
// System events (SPEC §2.2, §4.3)
// ---------------------------------------------------------------------------

/// A session or power change reported by the system-events thread.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SystemEventKind {
    /// The workstation was locked (`WTS_SESSION_LOCK`).
    Lock,
    /// `WTS_SESSION_UNLOCK`.
    Unlock,
    /// The machine is going to sleep (`PBT_APMSUSPEND`).
    Suspend,
    /// The machine woke up (`PBT_APMRESUMEAUTOMATIC` / `PBT_APMRESUMESUSPEND`).
    Resume,
    /// The session lost its console or remote connection (user switch, RDP).
    Disconnect,
    /// The session got a console or remote connection back.
    Connect,
    /// Log off or shut down is happening (`WM_ENDSESSION`). Final.
    EndSession,
}

/// A [`SystemEventKind`] stamped with the time it was received.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SystemEvent {
    /// Wall clock, UTC epoch ms.
    pub ts_ms: i64,
    /// Monotonic ms, on the same clock as [`Heartbeat::mono_ms`]: heartbeats
    /// sampled before the event are recognized by it.
    pub mono_ms: u64,
    pub kind: SystemEventKind,
}

// ---------------------------------------------------------------------------
// Enums stored in the DB
// ---------------------------------------------------------------------------

/// Activity state (SPEC §4.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum State {
    Active,
    Passive,
    Afk,
    Away,
}

/// Segment layer (SPEC §3.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Layer {
    Main,
    BgWatch,
    BgAudio,
}

/// Why the user is away (`segments.away_reason`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AwayReason {
    Lock,
    Sleep,
    Shutdown,
    Disconnect,
    Unknown,
}

/// App kind (`apps.kind`, SPEC §4.2): picks the AFK threshold and passive
/// policy defaults and the dashboard block.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AppKind {
    App,
    Browser,
    Game,
    System,
}

/// Lowercase exe names of the built-in browsers (SPEC §4.2). Keep in step
/// with migration 002, which classifies apps recorded before the list existed.
pub const BROWSER_EXES: &[&str] = &[
    "chrome.exe",
    "msedge.exe",
    "brave.exe",
    "vivaldi.exe",
    "opera.exe",
    "chromium.exe",
];

/// Lowercase exe names of music apps: their sound is listening, also while
/// their window can be seen (SPEC §3.3).
pub const MUSIC_EXES: &[&str] = &[
    "spotify.exe",
    "foobar2000.exe",
    "aimp.exe",
    "applemusic.exe",
    "itunes.exe",
    "youtube music.exe",
    "youtube-music.exe",
    "youtube-music-desktop-app.exe",
    "ytmdesktop.exe",
    "musicbee.exe",
    "mediamonkey.exe",
    "winamp.exe",
    "tidal.exe",
    "deezer.exe",
    "qobuz.exe",
    "amazon music.exe",
    "cider.exe",
    "music.ui.exe",
];

/// Hosts of web players for music: the same rule as [`MUSIC_EXES`].
pub const MUSIC_HOSTS: &[&str] = &[
    "music.youtube.com",
    "open.spotify.com",
    "music.apple.com",
    "listen.tidal.com",
    "tidal.com",
    "www.deezer.com",
    "soundcloud.com",
    "music.amazon.com",
    "play.qobuz.com",
];

/// Whether `url` is a page of a web player for music.
pub fn is_music_url(url: &str) -> bool {
    url.split_once("://").is_some_and(|(_, rest)| {
        let host = rest.split(['/', '?', '#', ':']).next().unwrap_or_default();
        MUSIC_HOSTS.iter().any(|h| host.eq_ignore_ascii_case(h))
    })
}

/// Lowercase exe names of games found outside game library folders (SPEC
/// §4.2): Battle.net installs into `Program Files`, and some games ship
/// their own launcher.
pub const GAME_EXES: &[&str] = &[
    "aion2.exe",
    "wow.exe",
    "wowclassic.exe",
    "overwatch.exe",
    "diablo iv.exe",
    "diablo iii64.exe",
    "hearthstone.exe",
    "sc2_x64.exe",
];

/// Lowercase path fragments of game library folders (SPEC §4.2): an exe
/// whose path contains one is a game. Paths are compared lowercase, with `/`
/// turned into `\`.
pub const GAME_DIRS: &[&str] = &[
    r"\steamapps\common\",
    r"\epic games\",
    r"\gog galaxy\games\",
    r"\gog games\",
    r"\ea games\",
    r"\ubisoft game launcher\games\",
    r"\riot games\",
    r"\xboxgames\",
];

/// Folders inside [`GAME_DIRS`] that hold launchers and tools, not games
/// (SPEC §4.2): their exes stay apps. Same matching as [`GAME_DIRS`].
pub const NON_GAME_DIRS: &[&str] = &[
    // Launchers
    r"\epic games\launcher\",
    r"\riot games\riot client\",
    // Tools installed through Steam
    r"\steamapps\common\wallpaper_engine\",
    r"\steamapps\common\steamvr\",
    r"\steamapps\common\soundpad\",
    r"\steamapps\common\lossless scaling\",
    r"\steamapps\common\steamworks shared\",
    r"\steamapps\common\blender\",
    r"\steamapps\common\fpsvr\",
    r"\steamapps\common\ovr advanced settings\",
    // Redistributable installers shipped with games
    r"\_commonredist\",
];

/// Lowercase exe names of known non-game tools that launchers install
/// (SPEC §4.2): they stay apps wherever they live, e.g. in a library folder
/// renamed by the user.
pub const NON_GAME_EXES: &[&str] = &[
    "wallpaper32.exe",
    "wallpaper64.exe",
    "webwallpaper32.exe",
    "vrmonitor.exe",
    "vrserver.exe",
    "vrcompositor.exe",
    "vrdashboard.exe",
    "vrstartup.exe",
    "vrwebhelper.exe",
    "soundpad.exe",
    "losslessscaling.exe",
    "blender.exe",
    "fpsvr.exe",
];

impl AppKind {
    /// The automatic kind of an app (SPEC §4.2) from its lowercase exe name
    /// and, when known, its full path: `Browser` for the built-in browser
    /// list; `Game` for the built-in game list or an exe inside a game
    /// library folder that is not a known tool ([`Self::is_known_tool`]);
    /// else `App`. A kind the user set always wins over this.
    pub fn detect(exe_name_lower: &str, exe_path: Option<&str>) -> Self {
        if BROWSER_EXES.contains(&exe_name_lower) {
            AppKind::Browser
        } else if GAME_EXES.contains(&exe_name_lower) {
            AppKind::Game
        } else if Self::is_known_tool(exe_name_lower, exe_path) {
            AppKind::App
        } else if exe_path.is_some_and(|p| GAME_DIRS.iter().any(|d| normalize_path(p).contains(d)))
        {
            AppKind::Game
        } else {
            AppKind::App
        }
    }

    /// Whether the app is a launcher or tool from [`NON_GAME_EXES`] or
    /// [`NON_GAME_DIRS`]: never a game by detection, even inside a library.
    pub fn is_known_tool(exe_name_lower: &str, exe_path: Option<&str>) -> bool {
        NON_GAME_EXES.contains(&exe_name_lower)
            || exe_path.is_some_and(|p| {
                let p = normalize_path(p);
                NON_GAME_DIRS.iter().any(|d| p.contains(d))
            })
    }
}

/// A path lowercased with `\` separators, for matching the folder lists.
fn normalize_path(path: &str) -> String {
    path.to_lowercase().replace('/', r"\")
}

/// Which passive signals count for an app (`apps.passive_policy`, SPEC §4.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PassivePolicy {
    All,
    /// Not the app's own sound and fullscreen: a game always has both.
    MicOnly,
    None,
}

impl PassivePolicy {
    /// The default of an app kind.
    pub const fn for_kind(kind: AppKind) -> Self {
        match kind {
            AppKind::App | AppKind::System | AppKind::Browser => PassivePolicy::All,
            AppKind::Game => PassivePolicy::MicOnly,
        }
    }

    /// The part of `signals` that counts. A video (SPEC §4.2.1) plays in a
    /// browser, never in the app `MicOnly` is for, so it counts there too.
    pub fn filter(self, signals: PassiveReason) -> PassiveReason {
        match self {
            PassivePolicy::All => signals,
            PassivePolicy::MicOnly => signals & (PassiveReason::MIC | PassiveReason::VIDEO),
            PassivePolicy::None => PassiveReason::NONE,
        }
    }
}

/// How idle time in an app is judged (SPEC §4.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IdleRules {
    pub threshold_ms: i64,
    pub policy: PassivePolicy,
}

/// Generates `as_str` / `parse` for an enum mapped to a DB `TEXT` column.
macro_rules! db_text_enum {
    ($ty:ident { $($variant:ident => $text:literal),+ $(,)? }) => {
        impl $ty {
            /// Every variant, in declaration order.
            pub const ALL: &'static [$ty] = &[$($ty::$variant),+];

            /// The value stored in the database.
            pub const fn as_str(self) -> &'static str {
                match self {
                    $($ty::$variant => $text),+
                }
            }

            /// Parses the database value.
            pub fn parse(s: &str) -> Result<Self> {
                match s {
                    $($text => Ok($ty::$variant),)+
                    _ => Err(Error::Invariant(format!(
                        concat!("unknown ", stringify!($ty), " value (len {})"),
                        s.len()
                    ))),
                }
            }
        }
    };
}

db_text_enum!(State { Active => "active", Passive => "passive", Afk => "afk", Away => "away" });
db_text_enum!(Layer { Main => "main", BgWatch => "bg_watch", BgAudio => "bg_audio" });
db_text_enum!(AppKind { App => "app", Browser => "browser", Game => "game", System => "system" });
db_text_enum!(PassivePolicy { All => "all", MicOnly => "mic_only", None => "none" });
db_text_enum!(AwayReason {
    Lock => "lock",
    Sleep => "sleep",
    Shutdown => "shutdown",
    Disconnect => "disconnect",
    Unknown => "unknown",
});

/// Bit flags for `segments.passive_reason`: which passive signals were present.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct PassiveReason(pub u8);

impl PassiveReason {
    pub const NONE: Self = Self(0);
    pub const AUDIO: Self = Self(1);
    pub const FULLSCREEN: Self = Self(2);
    pub const MIC: Self = Self(4);
    /// A video playing in a visible browser tab (SPEC §4.2.1).
    pub const VIDEO: Self = Self(8);

    pub const fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }

    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }
}

impl std::ops::BitOr for PassiveReason {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}

impl std::ops::BitAnd for PassiveReason {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self {
        Self(self.0 & rhs.0)
    }
}

impl std::ops::BitOrAssign for PassiveReason {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}

// ---------------------------------------------------------------------------
// Samples and segments (SPEC §3)
// ---------------------------------------------------------------------------

/// Identity of a sample after privacy filtering and state evaluation.
/// Consecutive samples with equal keys merge into one segment (SPEC §3.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SampleKey {
    pub layer: Layer,
    pub state: State,
    pub app_id: Option<AppId>,
    pub title_id: Option<TitleId>,
    pub url_id: Option<UrlId>,
    /// The URL's site; always follows `url_id` (SPEC §5).
    pub site_id: Option<SiteId>,
    pub alias_id: Option<AliasId>,
    /// "Private time" (ignore + record duration, or private mode).
    pub private: bool,
    pub away_reason: Option<AwayReason>,
}

impl SampleKey {
    /// A `main`-layer away sample (no app, SPEC §4.3).
    pub const fn away(reason: AwayReason) -> Self {
        Self {
            layer: Layer::Main,
            state: State::Away,
            app_id: None,
            title_id: None,
            url_id: None,
            site_id: None,
            alias_id: None,
            private: false,
            away_reason: Some(reason),
        }
    }
}

/// A time range `[start_ms, end_ms)` with one key; a row in `segments`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Segment {
    /// `None` until the writer inserts it.
    pub id: Option<SegmentId>,
    pub start_ms: i64,
    pub end_ms: i64,
    pub key: SampleKey,
    /// Denormalized from the url, for fast "top sites".
    pub site_id: Option<SiteId>,
    /// Hex salted SHA-256; alias segments only.
    pub addr_hash: Option<String>,
    pub passive_reason: PassiveReason,
    pub category_id: Option<CategoryId>,
    pub category_manual: bool,
}

impl Segment {
    /// A new, not yet stored segment. Fails if `end_ms < start_ms` (SPEC §2.3).
    pub fn new(start_ms: i64, end_ms: i64, key: SampleKey) -> Result<Self> {
        if end_ms < start_ms {
            return Err(Error::Invariant(format!(
                "segment end before start (by {} ms)",
                start_ms - end_ms
            )));
        }
        Ok(Self {
            id: None,
            start_ms,
            end_ms,
            site_id: key.site_id,
            key,
            addr_hash: None,
            passive_reason: PassiveReason::NONE,
            category_id: None,
            category_manual: false,
        })
    }

    pub const fn duration_ms(&self) -> i64 {
        self.end_ms - self.start_ms
    }
}

// ---------------------------------------------------------------------------
// Clock (SPEC §1)
// ---------------------------------------------------------------------------

/// Source of time for the collector. Tests use [`FakeClock`].
pub trait Clock: Send + Sync {
    /// Wall clock, UTC epoch ms. May jump (time change, NTP).
    fn now_ms(&self) -> i64;
    /// Monotonic ms since an arbitrary origin. Never goes backwards.
    fn mono_ms(&self) -> u64;
}

/// The real clock: `SystemTime` for wall time, `Instant` for monotonic time.
#[derive(Debug, Clone, Copy)]
pub struct SystemClock {
    origin: Instant,
}

impl SystemClock {
    pub fn new() -> Self {
        Self {
            origin: Instant::now(),
        }
    }
}

impl Default for SystemClock {
    fn default() -> Self {
        Self::new()
    }
}

impl Clock for SystemClock {
    fn now_ms(&self) -> i64 {
        match SystemTime::now().duration_since(UNIX_EPOCH) {
            Ok(d) => i64::try_from(d.as_millis()).unwrap_or(i64::MAX),
            // System clock set before 1970: report negative ms rather than panic.
            Err(e) => -i64::try_from(e.duration().as_millis()).unwrap_or(i64::MAX),
        }
    }

    fn mono_ms(&self) -> u64 {
        u64::try_from(self.origin.elapsed().as_millis()).unwrap_or(u64::MAX)
    }
}

/// A manually driven clock for deterministic tests.
///
/// [`advance`](Self::advance) moves both clocks together; [`jump_wall`](Self::jump_wall)
/// moves only the wall clock, simulating a time change.
#[derive(Debug, Default)]
pub struct FakeClock {
    wall_ms: AtomicI64,
    mono_ms: AtomicU64,
}

impl FakeClock {
    /// Starts at wall time `wall_ms` and monotonic time 0.
    pub fn new(wall_ms: i64) -> Self {
        Self {
            wall_ms: AtomicI64::new(wall_ms),
            mono_ms: AtomicU64::new(0),
        }
    }

    /// Advances wall and monotonic time by `ms`.
    pub fn advance(&self, ms: u64) {
        self.mono_ms.fetch_add(ms, Ordering::SeqCst);
        self.wall_ms
            .fetch_add(i64::try_from(ms).unwrap_or(i64::MAX), Ordering::SeqCst);
    }

    /// Shifts only the wall clock by `delta_ms` (may be negative).
    pub fn jump_wall(&self, delta_ms: i64) {
        self.wall_ms.fetch_add(delta_ms, Ordering::SeqCst);
    }
}

impl Clock for FakeClock {
    fn now_ms(&self) -> i64 {
        self.wall_ms.load(Ordering::SeqCst)
    }

    fn mono_ms(&self) -> u64 {
        self.mono_ms.load(Ordering::SeqCst)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const T0: i64 = 1_765_000_000_000;

    fn active_key(app: i64) -> SampleKey {
        SampleKey {
            layer: Layer::Main,
            state: State::Active,
            app_id: Some(AppId(app)),
            title_id: Some(TitleId(1)),
            url_id: None,
            site_id: None,
            alias_id: None,
            private: false,
            away_reason: None,
        }
    }

    #[test]
    fn fake_clock_advances_deterministically() {
        let c = FakeClock::new(T0);
        assert_eq!((c.now_ms(), c.mono_ms()), (T0, 0));
        c.advance(1000);
        c.advance(500);
        assert_eq!((c.now_ms(), c.mono_ms()), (T0 + 1500, 1500));
    }

    #[test]
    fn fake_clock_wall_jump_leaves_monotonic_alone() {
        let c = FakeClock::new(T0);
        c.advance(1000);
        c.jump_wall(-3_600_000);
        assert_eq!(c.now_ms(), T0 + 1000 - 3_600_000);
        assert_eq!(c.mono_ms(), 1000);
    }

    #[test]
    fn fake_clock_is_usable_as_dyn_clock_across_threads() {
        let c = std::sync::Arc::new(FakeClock::new(T0));
        let dyn_c: std::sync::Arc<dyn Clock> = c.clone();
        std::thread::spawn(move || c.advance(42))
            .join()
            .expect("thread");
        assert_eq!(dyn_c.mono_ms(), 42);
    }

    #[test]
    fn system_clock_is_monotonic_and_plausible() {
        let c = SystemClock::new();
        let a = c.mono_ms();
        let b = c.mono_ms();
        assert!(b >= a);
        assert!(c.now_ms() > T0 - 365 * 86_400_000);
    }

    #[test]
    fn db_enums_round_trip() {
        for s in State::ALL {
            assert_eq!(State::parse(s.as_str()).expect("state"), *s);
        }
        for l in Layer::ALL {
            assert_eq!(Layer::parse(l.as_str()).expect("layer"), *l);
        }
        for r in AwayReason::ALL {
            assert_eq!(AwayReason::parse(r.as_str()).expect("reason"), *r);
        }
        for k in AppKind::ALL {
            assert_eq!(AppKind::parse(k.as_str()).expect("kind"), *k);
        }
        assert!(State::parse("idle").is_err());
        assert_eq!(Layer::BgWatch.as_str(), "bg_watch");
    }

    #[test]
    fn browsers_come_from_the_exe_list() {
        for exe in BROWSER_EXES {
            assert_eq!(AppKind::detect(exe, None), AppKind::Browser, "{exe}");
        }
        assert_eq!(AppKind::detect("code.exe", None), AppKind::App);
        assert_eq!(AppKind::detect("firefox.exe", None), AppKind::App);
        // The lists are lowercase and callers pass lowercase names.
        for list in [
            BROWSER_EXES,
            GAME_EXES,
            GAME_DIRS,
            NON_GAME_DIRS,
            NON_GAME_EXES,
            MUSIC_EXES,
            MUSIC_HOSTS,
        ] {
            assert!(list.iter().all(|e| *e == e.to_lowercase()));
        }
    }

    #[test]
    fn music_players_on_the_web_are_known_by_their_host() {
        assert!(is_music_url("https://music.youtube.com/watch?v=a"));
        assert!(is_music_url("https://open.spotify.com"));
        assert!(!is_music_url("https://www.youtube.com/watch?v=a"));
        assert!(!is_music_url("https://example.com/music.youtube.com/"));
        assert!(!is_music_url("music.youtube.com"));
    }

    #[test]
    fn known_tools_in_library_folders_stay_apps() {
        let steam = r"E:\SteamLibrary\steamapps\common";
        for (exe, path) in [
            (
                "wallpaper64.exe",
                format!(r"{steam}\wallpaper_engine\wallpaper64.exe"),
            ),
            (
                "ui32.exe",
                format!(r"{steam}\wallpaper_engine\bin\ui32.exe"),
            ),
            (
                "vrmonitor.exe",
                format!(r"{steam}\SteamVR\bin\win64\vrmonitor.exe"),
            ),
            ("soundpad.exe", format!(r"{steam}\Soundpad\Soundpad.exe")),
            (
                "losslessscaling.exe",
                format!(r"{steam}\Lossless Scaling\LosslessScaling.exe"),
            ),
            (
                "vc_redist.x64.exe",
                format!(r"{steam}\Game\_CommonRedist\vcredist\vc_redist.x64.exe"),
            ),
            // A known tool exe in an unexpected folder.
            ("soundpad.exe", format!(r"{steam}\Sound Pad\soundpad.exe")),
        ] {
            assert!(AppKind::is_known_tool(exe, Some(&path)), "{path}");
            assert_eq!(AppKind::detect(exe, Some(&path)), AppKind::App, "{path}");
        }
        // Games next to them are still games.
        let game = format!(r"{steam}\SteamVRGame\game.exe");
        assert_eq!(AppKind::detect("game.exe", Some(&game)), AppKind::Game);
        assert!(!AppKind::is_known_tool("game.exe", Some(&game)));
    }

    #[test]
    fn games_come_from_the_exe_list_and_library_folders() {
        assert_eq!(AppKind::detect("aion2.exe", None), AppKind::Game);
        let detect = |path: &str| AppKind::detect("x.exe", Some(path));
        for path in [
            r"E:\SteamLibrary\steamapps\common\AION2\Aion2\Binaries\Win64\AION2.exe",
            r"C:\Program Files (x86)\Steam\steamapps\common\Game\game.exe",
            r"D:\Epic Games\Fortnite\FortniteClient-Win64-Shipping.exe",
            r"C:\GOG Games\Witcher 3\bin\x64\witcher3.exe",
            r"C:\Program Files (x86)\GOG Galaxy\Games\Cyberpunk 2077\bin\x64\Cyberpunk2077.exe",
            r"C:\Riot Games\VALORANT\live\VALORANT.exe",
            r"C:\XboxGames\Starfield\Content\Starfield.exe",
            "c:/program files/ea games/game/game.exe",
        ] {
            assert_eq!(detect(path), AppKind::Game, "{path}");
        }
        for path in [
            r"C:\Program Files (x86)\Steam\steam.exe",
            r"C:\Program Files (x86)\Epic Games\Launcher\Portal\Binaries\Win64\EpicGamesLauncher.exe",
            r"C:\Riot Games\Riot Client\RiotClientServices.exe",
            r"C:\Program Files (x86)\GOG Galaxy\GalaxyClient.exe",
            r"C:\Program Files\JetBrains\RustRover\bin\rustrover64.exe",
        ] {
            assert_eq!(detect(path), AppKind::App, "{path}");
        }
        // The browser list wins over a library folder.
        assert_eq!(
            AppKind::detect("chrome.exe", Some(r"C:\Riot Games\chrome.exe")),
            AppKind::Browser
        );
    }

    #[test]
    fn passive_reason_bits_match_schema() {
        let r = PassiveReason::AUDIO | PassiveReason::MIC;
        assert_eq!(r.0, 5);
        assert!(r.contains(PassiveReason::AUDIO));
        assert!(!r.contains(PassiveReason::FULLSCREEN));
        assert!(PassiveReason::NONE.is_empty());
    }

    #[test]
    fn sample_keys_differ_on_any_field() {
        let a = active_key(1);
        assert_eq!(a, active_key(1));
        assert_ne!(a, active_key(2));
        assert_ne!(
            a,
            SampleKey {
                state: State::Afk,
                ..a
            }
        );
        assert_eq!(SampleKey::away(AwayReason::Lock).app_id, None);
    }

    #[test]
    fn segment_rejects_negative_duration() {
        let s = Segment::new(T0, T0 + HEARTBEAT_MS, active_key(1)).expect("valid");
        assert_eq!(s.duration_ms(), 1000);
        assert!(Segment::new(T0, T0 - 1, active_key(1)).is_err());
        assert!(Segment::new(T0, T0, active_key(1)).is_ok());
    }

    #[test]
    fn heartbeat_input_ms_takes_latest_of_keyboard_and_gamepad() {
        let mut hb = Heartbeat {
            ts_ms: T0,
            mono_ms: 0,
            window: None,
            last_input_ms: T0 - 5000,
            last_gamepad_ms: None,
            last_synthetic_ms: None,
            audio_focused: false,
            fullscreen: false,
            mic_active: false,
            audible_others: Arc::default(),
        };
        assert_eq!(hb.input_ms(), T0 - 5000);
        hb.last_gamepad_ms = Some(T0 - 1000);
        assert_eq!(hb.input_ms(), T0 - 1000);
        hb.last_gamepad_ms = Some(T0 - 9000);
        assert_eq!(hb.input_ms(), T0 - 5000);
    }
}
