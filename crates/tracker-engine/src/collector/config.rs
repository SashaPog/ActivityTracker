//! The settings the collector goes by.

use std::path::Path;

use rusqlite::Connection;
use tracker_base::privacy::Incognito;
use tracker_base::web::url::QueryAllowlist;

use super::gate::Policy;
use tracker_store::repo::privacy_rules;
use tracker_store::salt::Salt;
use tracker_store::settings::{
    AFK_TRUST_SYNTHETIC, DEFAULT_PASSIVE_CAP_H, PASSIVE_CAP_H, PRIVACY_INCOGNITO, PRIVATE_MODE,
    QUERY_ALLOWLIST,
};
use tracker_store::{Result, StoreError};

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
    /// Input that a program made counts as input (SPEC §2.2.1).
    pub trust_synthetic: bool,
    /// What the privacy gate goes by.
    pub policy: Policy,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            passive_cap_h: DEFAULT_PASSIVE_CAP_H,
            trust_synthetic: false,
            policy: Policy::default(),
        }
    }
}

impl Config {
    /// As stored.
    pub fn read(conn: &Connection) -> Result<Self> {
        Ok(Self {
            passive_cap_h: PASSIVE_CAP_H.read(conn)?,
            trust_synthetic: AFK_TRUST_SYNTHETIC.read(conn)?,
            policy: policy(conn)?,
        })
    }
}

fn policy(conn: &Connection) -> Result<Policy> {
    Ok(Policy {
        rules: privacy_rules(conn)?,
        salt: salt(conn)?,
        private_mode: PRIVATE_MODE.read(conn)?,
        incognito: match PRIVACY_INCOGNITO.read(conn)?.as_str() {
            "not_tracked" => Incognito::NotTracked,
            _ => Incognito::TimeOnly,
        },
        allowlist: QueryAllowlist::with_setting(QUERY_ALLOWLIST.read(conn)?),
    })
}

/// The salt beside the database; a database in memory has none.
fn salt(conn: &Connection) -> Result<Salt> {
    let file = conn.path().filter(|p| !p.is_empty());
    let Some(dir) = file.and_then(|p| Path::new(p).parent()) else {
        return Ok(Salt::default());
    };
    Salt::load_or_create(dir).map_err(|source| StoreError::File {
        what: "salt",
        source,
    })
}
