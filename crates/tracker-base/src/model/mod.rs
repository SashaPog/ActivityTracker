//! Core data model: heartbeats from the sampler, segment keys and segments
//! produced by the collector, and the [`Clock`] abstraction (SPEC §1, §2.1, §3).
//!
//! Everything here is plain data and platform-neutral.

mod app;
mod clock;
mod heartbeat;
mod ids;
mod segment;
mod state;
mod text_enum;

pub use app::{
    AppKind, CountList, CountPart, GAME_DIRS, GAME_EXES, IdleRules, MUSIC_EXES, MUSIC_HOSTS,
    NON_GAME_DIRS, NON_GAME_EXES, PassivePolicy, is_music_url,
};
pub use clock::{Clock, FakeClock, SystemClock};
pub use heartbeat::{
    AudioSource, HEARTBEAT_MS, Heartbeat, Rect, SideWindow, SystemEvent, SystemEventKind,
    WindowInfo,
};
pub use ids::{AliasId, AppId, CategoryId, KeptId, RuleId, SegmentId, SiteId, TitleId, UrlId};
pub use segment::{AddrHash, SampleKey, Segment};
pub use state::{AwayReason, Layer, PassiveReason, State};
pub(crate) use text_enum::db_text_enum;

#[cfg(test)]
mod tests;
