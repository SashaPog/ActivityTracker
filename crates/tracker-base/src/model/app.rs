//! App kinds and how they are detected, and what their idle time means
//! (SPEC §4.2).

use super::state::PassiveReason;
use super::text_enum::db_text_enum;
use crate::browsers;

/// App kind (`apps.kind`, SPEC §4.2): picks the AFK threshold and passive
/// policy defaults and the dashboard block.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum AppKind {
    #[default]
    App,
    Browser,
    Game,
    System,
}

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
        if browsers::by_exe(exe_name_lower).is_some() {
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

/// Which passive signals count for an app (SPEC §4.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PassivePolicy {
    /// The signals its idle time may be passive for.
    pub allowed: PassiveReason,
    /// A call counts wherever it is held: a game is played while talking.
    pub any_call: bool,
}

impl PassivePolicy {
    /// The signals of an app kind, unless the user chose others. A game
    /// always plays sound and fills the screen, so those say nothing.
    pub const fn default_signals(kind: AppKind) -> PassiveReason {
        match kind {
            AppKind::App | AppKind::System | AppKind::Browser => PassiveReason::ALL,
            AppKind::Game => PassiveReason(PassiveReason::MIC.0 | PassiveReason::VIDEO.0),
        }
    }

    /// The policy of an app of `kind` with the user's own `signals`, if any.
    pub const fn new(kind: AppKind, signals: Option<PassiveReason>) -> Self {
        let allowed = match signals {
            Some(signals) => signals,
            None => Self::default_signals(kind),
        };
        Self {
            allowed,
            any_call: matches!(kind, AppKind::Game),
        }
    }

    /// The part of `signals` that counts.
    pub fn filter(self, mut signals: PassiveReason) -> PassiveReason {
        if self.any_call && signals.contains(PassiveReason::CALL_ELSEWHERE) {
            signals |= PassiveReason::MIC;
        }
        signals & self.allowed
    }
}

/// What the block and allow lists are about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CountPart {
    Passive,
    Background,
}

/// Which of a part's two lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CountList {
    /// What is in it does not count.
    Block,
    /// Only what is in it counts.
    Allow,
}

db_text_enum!(CountPart { Passive => "passive", Background => "background" });
db_text_enum!(CountList { Block => "block", Allow => "allow" });

/// How idle time in an app is judged (SPEC §4.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IdleRules {
    pub threshold_ms: i64,
    pub policy: PassivePolicy,
}

db_text_enum!(AppKind { App => "app", Browser => "browser", Game => "game", System => "system" });
