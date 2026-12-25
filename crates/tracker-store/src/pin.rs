//! The PIN (SPEC §6.5): an Argon2id hash in the settings, and the lockout
//! after wrong tries. The PIN itself is stored and logged nowhere.

use argon2::password_hash::phc::PasswordHash;
use argon2::password_hash::{PasswordHasher, PasswordVerifier};
use argon2::{Algorithm, Argon2, Params, Version};
use rusqlite::Connection;
use tracker_base::error::Error;

use crate::Result;
use crate::settings::{PIN_FAILURES, PIN_HASH, PIN_LOCKED_UNTIL_MS};

/// Argon2id with 19 MiB, 2 passes and 1 lane.
const MEMORY_KIB: u32 = 19 * 1024;
const PASSES: u32 = 2;
const LANES: u32 = 1;

/// Wrong tries before the first lockout.
pub const FREE_TRIES: u32 = 5;
const FIRST_LOCKOUT_MS: i64 = 60_000;
const LONGEST_LOCKOUT_MS: i64 = 3_600_000;

/// What a try of a PIN gave.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Try {
    Right,
    Wrong,
    /// Too many wrong ones: none is looked at before `until_ms`.
    LockedOut {
        until_ms: i64,
    },
}

/// Whether a PIN is set.
pub fn has_pin(conn: &Connection) -> Result<bool> {
    Ok(PIN_HASH.read_stored(conn)?.is_some())
}

fn hasher() -> Result<Argon2<'static>> {
    let params = Params::new(MEMORY_KIB, PASSES, LANES, None).map_err(invariant)?;
    Ok(Argon2::new(Algorithm::Argon2id, Version::V0x13, params))
}

fn invariant(e: impl std::fmt::Display) -> Error {
    Error::Invariant(format!("pin hash: {e}"))
}

/// Sets the PIN, 4 to 8 digits. The caller has checked that it may.
pub fn set_pin(conn: &Connection, pin: &str) -> Result<()> {
    if !(4..=8).contains(&pin.len()) || !pin.bytes().all(|b| b.is_ascii_digit()) {
        return Err(Error::InvalidSetting {
            key: "pin",
            reason: "must be 4 to 8 digits",
        }
        .into());
    }
    let mut salt = [0; 16];
    getrandom::fill(&mut salt).map_err(invariant)?;
    let hash = hasher()?
        .hash_password_with_salt(pin.as_bytes(), &salt)
        .map_err(invariant)?;
    PIN_HASH.write(conn, hash.to_string())?;
    forget_tries(conn)?;
    tracing::info!("pin set");
    Ok(())
}

pub fn remove_pin(conn: &Connection) -> Result<()> {
    PIN_HASH.reset(conn)?;
    forget_tries(conn)?;
    tracing::info!("pin removed");
    Ok(())
}

fn forget_tries(conn: &Connection) -> Result<()> {
    PIN_FAILURES.reset(conn)?;
    PIN_LOCKED_UNTIL_MS.reset(conn)
}

/// Tries `pin` at `now_ms`. Without a PIN everything is right.
pub fn try_pin(conn: &Connection, pin: &str, now_ms: i64) -> Result<Try> {
    let Some(stored) = PIN_HASH.read_stored(conn)? else {
        return Ok(Try::Right);
    };
    let until_ms = PIN_LOCKED_UNTIL_MS.read(conn)?;
    if now_ms < until_ms {
        return Ok(Try::LockedOut { until_ms });
    }
    let hash = PasswordHash::new(&stored).map_err(invariant)?;
    if hasher()?.verify_password(pin.as_bytes(), &hash).is_ok() {
        forget_tries(conn)?;
        return Ok(Try::Right);
    }
    let failures = PIN_FAILURES.read(conn)?.saturating_add(1);
    PIN_FAILURES.write(conn, failures)?;
    tracing::info!(failures, "wrong pin");
    let Some(doublings) = failures.checked_sub(FREE_TRIES) else {
        return Ok(Try::Wrong);
    };
    let lockout = FIRST_LOCKOUT_MS
        .saturating_mul(1 << doublings.min(20))
        .min(LONGEST_LOCKOUT_MS);
    let until_ms = now_ms.saturating_add(lockout);
    PIN_LOCKED_UNTIL_MS.write(conn, until_ms)?;
    Ok(Try::LockedOut { until_ms })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::open_in_memory;

    #[test]
    fn only_the_right_pin_opens_and_it_is_not_stored() {
        let conn = open_in_memory().expect("db");
        assert!(!has_pin(&conn).expect("has"));
        assert_eq!(try_pin(&conn, "anything", 0).expect("try"), Try::Right);
        for bad in ["123", "123456789", "12a4", "١٢٣٤", ""] {
            assert!(set_pin(&conn, bad).is_err(), "{bad}");
        }
        set_pin(&conn, "0429").expect("set");
        let stored = PIN_HASH.read(&conn).expect("hash");
        assert!(
            stored.starts_with("$argon2id$v=19$m=19456,t=2,p=1$"),
            "{stored}"
        );
        assert!(!stored.contains("0429"));
        assert_eq!(try_pin(&conn, "0429", 0).expect("try"), Try::Right);
        assert_eq!(try_pin(&conn, "0428", 0).expect("try"), Try::Wrong);
        remove_pin(&conn).expect("remove");
        assert!(!has_pin(&conn).expect("has"));
    }

    #[test]
    fn the_lockout_starts_at_the_fifth_wrong_try_and_doubles_up_to_an_hour() {
        let conn = open_in_memory().expect("db");
        set_pin(&conn, "1234").expect("set");
        let mut now = 0;
        for _ in 1..FREE_TRIES {
            assert_eq!(try_pin(&conn, "0000", now).expect("try"), Try::Wrong);
        }
        for minutes in [1, 2, 4, 8, 16, 32, 60, 60] {
            let until_ms = now + minutes * 60_000;
            let locked = Try::LockedOut { until_ms };
            assert_eq!(try_pin(&conn, "0000", now).expect("try"), locked);
            // Also the right one has to wait, and waiting adds nothing.
            let early = try_pin(&conn, "1234", until_ms - 1).expect("try");
            assert_eq!(early, locked);
            now = until_ms;
        }
        assert_eq!(try_pin(&conn, "1234", now).expect("try"), Try::Right);
        assert_eq!(try_pin(&conn, "0000", now).expect("try"), Try::Wrong);
    }
}
