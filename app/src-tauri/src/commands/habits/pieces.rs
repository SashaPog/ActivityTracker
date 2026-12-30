//! The pieces of a range, read once for the cards that ask together (task
//! 7.12.6): the four of Detailed each need the whole range.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use rusqlite::Connection;
use tracker_stats::{self as stats, Piece, TimeRange};
use tracker_store::Result;

/// How long what was read is held: the cards ask within a moment, and a
/// month of pieces is not to stay in memory.
const HELD: Duration = Duration::from_secs(5);

struct Kept {
    range: TimeRange,
    /// `PRAGMA data_version`: moves with every write by another connection.
    version: i64,
    pieces: Arc<Vec<Piece>>,
}

/// The last range read. `conn` must be the same one every time, and one that
/// does not write: its own writes don't move the version.
#[derive(Clone, Default)]
pub(super) struct PieceCache(Arc<Mutex<Option<Kept>>>);

impl PieceCache {
    pub(super) fn read(&self, conn: &Connection, range: TimeRange) -> Result<Arc<Vec<Piece>>> {
        let version: i64 = conn.query_row("PRAGMA data_version", [], |r| r.get(0))?;
        let mut kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(k) = kept.as_ref()
            && k.range == range
            && k.version == version
        {
            return Ok(Arc::clone(&k.pieces));
        }
        let pieces = Arc::new(stats::timeline(conn, range)?);
        *kept = Some(Kept {
            range,
            version,
            pieces: Arc::clone(&pieces),
        });
        drop(kept);
        self.forget_later();
        Ok(pieces)
    }

    fn forget(&self) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = None;
    }

    fn forget_later(&self) {
        let cache = self.clone();
        std::thread::spawn(move || {
            std::thread::sleep(HELD);
            cache.forget();
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: TimeRange = TimeRange {
        from_ms: 0,
        to_ms: 10_000,
    };

    fn write(conn: &Connection, start: i64) {
        conn.execute(
            "INSERT INTO segments (start_ms, end_ms, state, private) VALUES (?1, ?1 + 500, 'active', 1)",
            [start],
        )
        .expect("row");
    }

    #[test]
    fn the_same_range_is_read_once_until_something_is_written() {
        let dir = std::env::temp_dir().join(format!("piece-cache-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("dir");
        let path = dir.join("test.db");
        let writer = tracker_store::open(&path).expect("writer");
        write(&writer, 0);
        let reader = tracker_store::open(&path).expect("reader");
        let cache = PieceCache::default();

        let first = cache.read(&reader, ALL).expect("first");
        let again = cache.read(&reader, ALL).expect("again");
        assert!(Arc::ptr_eq(&first, &again));

        write(&writer, 5_000);
        let after = cache.read(&reader, ALL).expect("after");
        assert_eq!((first.len(), after.len()), (1, 2));

        cache.forget();
        let fresh = cache.read(&reader, ALL).expect("fresh");
        assert!(!Arc::ptr_eq(&after, &fresh));

        drop((reader, writer));
        std::fs::remove_dir_all(&dir).expect("clean up");
    }
}
