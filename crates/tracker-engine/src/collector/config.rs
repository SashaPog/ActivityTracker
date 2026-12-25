//! The settings the collector goes by.

use rusqlite::Connection;
use tracker_base::web::url::QueryAllowlist;

use super::gate::Policy;
use tracker_store::Result;
use tracker_store::settings::{DEFAULT_PASSIVE_CAP_H, PASSIVE_CAP_H, QUERY_ALLOWLIST};

/// A changed setting, and a changed rule of an app, reach the running
/// collector in one way: as a new `Config` ([`Runtime::configure`]). The idle
/// rules themselves stay in the database, since they depend on the app in
/// front; with a new `Config` they are read again.
///
/// [`Runtime::configure`]: crate::runtime::Runtime::configure
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// Idle time is AFK once the last input is longer ago (SPEC §4.2.1).
    pub passive_cap_h: u32,
    /// What the privacy gate goes by.
    pub policy: Policy,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            passive_cap_h: DEFAULT_PASSIVE_CAP_H,
            policy: Policy::default(),
        }
    }
}

impl Config {
    /// As stored.
    pub fn read(conn: &Connection) -> Result<Self> {
        Ok(Self {
            passive_cap_h: PASSIVE_CAP_H.read(conn)?,
            policy: Policy {
                allowlist: QueryAllowlist::with_setting(QUERY_ALLOWLIST.read(conn)?),
                ..Policy::default()
            },
        })
    }
}
