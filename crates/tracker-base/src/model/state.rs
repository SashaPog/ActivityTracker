//! State, layer and the reasons behind them (SPEC §4).

use super::text_enum::db_text_enum;

/// Activity state (SPEC §4.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(rename = "FocusState"))]
#[serde(rename_all = "snake_case")]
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
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum AwayReason {
    Lock,
    Sleep,
    Shutdown,
    Disconnect,
    Unknown,
}

db_text_enum!(State { Active => "active", Passive => "passive", Afk => "afk", Away => "away" });
db_text_enum!(Layer { Main => "main", BgWatch => "bg_watch", BgAudio => "bg_audio" });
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
    /// A video playing in the window in front (SPEC §4.2.1).
    pub const VIDEO: Self = Self(8);
    /// An app other than the one in front records: a call elsewhere. It
    /// counts only for a game, as [`Self::MIC`], and is never stored.
    pub const CALL_ELSEWHERE: Self = Self(16);
    /// Every signal that is stored.
    pub const ALL: Self = Self(15);

    pub const fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }

    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// `self` without the bits of `other`.
    pub const fn without(self, other: Self) -> Self {
        Self(self.0 & !other.0)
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
