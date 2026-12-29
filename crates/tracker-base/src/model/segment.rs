//! Sample keys and segments (SPEC §3).

use super::ids::{AliasId, AppId, CategoryId, KeptId, SegmentId, SiteId, TitleId, UrlId};
use super::state::{AwayReason, Layer, PassiveReason, State};
use crate::error::{Error, Result};

/// Salted SHA-256 of an address (SPEC §6.4).
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct AddrHash(pub [u8; 32]);

impl std::fmt::Debug for AddrHash {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("AddrHash(..)")
    }
}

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
    /// Of the address an alias rule matched: time of two addresses under one
    /// alias stays apart.
    pub addr_hash: Option<AddrHash>,
    /// The names an alias rule keeps behind this time: two of them stay apart,
    /// so that each gets its own back.
    pub kept_id: Option<KeptId>,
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
            kept_id: None,
            addr_hash: None,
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
            passive_reason: PassiveReason::NONE,
            category_id: None,
            category_manual: false,
        })
    }
}
