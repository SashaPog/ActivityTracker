//! Reads (SPEC §5.2): aggregates over segments for the UI.
//!
//! Every query takes a `[from_ms, to_ms)` range and clips segments to it, so a
//! segment crossing a range edge counts only its overlapping part.

use rusqlite::{Connection, params};

use crate::error::Result;

/// Time spent in one (app, window title, state) triple within a range.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TitleTotal {
    /// Lowercase exe name; `None` for "Desktop" (no foreground window) and
    /// for `away` segments.
    pub exe_name: Option<String>,
    /// Window title; `None` when the title was empty.
    pub title: Option<String>,
    /// Segment state: `active`, `passive`, `afk` or `away`.
    pub state: String,
    /// Summed `main`-layer duration in the range, in ms.
    pub duration_ms: i64,
}

/// Main-layer time per (app, title, state) in `[from_ms, to_ms)`, longest
/// first.
///
/// Phase-1 minimal output; the real dashboard queries live in `stats/`
/// (task 3.2).
pub fn time_by_title(conn: &Connection, from_ms: i64, to_ms: i64) -> Result<Vec<TitleTotal>> {
    let mut stmt = conn.prepare_cached(
        "SELECT a.exe_name, t.text, s.state, \
                sum(min(s.end_ms, ?2) - max(s.start_ms, ?1)) AS dur \
         FROM segments s \
         LEFT JOIN apps a ON a.id = s.app_id \
         LEFT JOIN titles t ON t.id = s.title_id \
         WHERE s.layer = 'main' AND s.end_ms > ?1 AND s.start_ms < ?2 \
         GROUP BY s.app_id, s.title_id, s.state \
         HAVING dur > 0 \
         ORDER BY dur DESC, a.exe_name, t.text, s.state",
    )?;
    let rows = stmt
        .query_map(params![from_ms, to_ms], |r| {
            Ok(TitleTotal {
                exe_name: r.get(0)?,
                title: r.get(1)?,
                state: r.get(2)?,
                duration_ms: r.get(3)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(rows)
}

/// Main-layer time in one state within a range.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StateTotal {
    /// `active`, `passive`, `afk` or `away`.
    pub state: String,
    /// Summed `main`-layer duration in the range, in ms.
    pub duration_ms: i64,
}

/// Main-layer time per state in `[from_ms, to_ms)`, in the fixed order
/// active, passive, afk, away. States with no time are omitted.
///
/// Phase-2 minimal output; superseded by `stats_summary` (task 3.2).
pub fn time_by_state(conn: &Connection, from_ms: i64, to_ms: i64) -> Result<Vec<StateTotal>> {
    let mut stmt = conn.prepare_cached(
        "SELECT s.state, sum(min(s.end_ms, ?2) - max(s.start_ms, ?1)) AS dur \
         FROM segments s \
         WHERE s.layer = 'main' AND s.end_ms > ?1 AND s.start_ms < ?2 \
         GROUP BY s.state \
         HAVING dur > 0 \
         ORDER BY CASE s.state WHEN 'active' THEN 0 WHEN 'passive' THEN 1 \
                  WHEN 'afk' THEN 2 ELSE 3 END",
    )?;
    let rows = stmt
        .query_map(params![from_ms, to_ms], |r| {
            Ok(StateTotal {
                state: r.get(0)?,
                duration_ms: r.get(1)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{open_in_memory, upsert_app, upsert_title};

    fn seg(
        conn: &Connection,
        start: i64,
        end: i64,
        layer: &str,
        app: Option<i64>,
        title: Option<i64>,
    ) {
        seg_in(conn, start, end, layer, "active", app, title);
    }

    fn seg_in(
        conn: &Connection,
        start: i64,
        end: i64,
        layer: &str,
        state: &str,
        app: Option<i64>,
        title: Option<i64>,
    ) {
        let away_reason = (state == "away").then_some("lock");
        conn.execute(
            "INSERT INTO segments (start_ms, end_ms, layer, state, app_id, title_id, away_reason) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![start, end, layer, state, app, title, away_reason],
        )
        .expect("insert");
    }

    fn total(exe: Option<&str>, title: Option<&str>, ms: i64) -> TitleTotal {
        total_in(exe, title, "active", ms)
    }

    fn total_in(exe: Option<&str>, title: Option<&str>, state: &str, ms: i64) -> TitleTotal {
        TitleTotal {
            exe_name: exe.map(Into::into),
            title: title.map(Into::into),
            state: state.into(),
            duration_ms: ms,
        }
    }

    fn state_total(state: &str, ms: i64) -> StateTotal {
        StateTotal {
            state: state.into(),
            duration_ms: ms,
        }
    }

    #[test]
    fn sums_per_app_and_title_longest_first() {
        let conn = open_in_memory().expect("db");
        let code = upsert_app(&conn, "code.exe", None, 0).expect("app").0;
        let chrome = upsert_app(&conn, "chrome.exe", None, 0).expect("app").0;
        let a = upsert_title(&conn, "a.rs").expect("title").0;
        let docs = upsert_title(&conn, "Docs").expect("title").0;
        seg(&conn, 0, 100, "main", Some(code), Some(a));
        seg(&conn, 100, 400, "main", Some(chrome), Some(docs));
        seg(&conn, 400, 450, "main", Some(code), Some(a));
        seg(&conn, 450, 470, "main", None, None);
        seg(&conn, 450, 900, "bg_audio", Some(chrome), Some(docs));

        assert_eq!(
            time_by_title(&conn, 0, 1000).expect("query"),
            [
                total(Some("chrome.exe"), Some("Docs"), 300),
                total(Some("code.exe"), Some("a.rs"), 150),
                total(None, None, 20),
            ]
        );
    }

    #[test]
    fn clips_to_the_range() {
        let conn = open_in_memory().expect("db");
        let code = upsert_app(&conn, "code.exe", None, 0).expect("app").0;
        seg(&conn, 0, 1000, "main", Some(code), None); // crosses `from`
        seg(&conn, 1500, 3000, "main", Some(code), None); // crosses `to`
        seg(&conn, 3000, 4000, "main", Some(code), None); // starts at `to`: excluded
        seg(&conn, 0, 500, "main", None, None); // ends before `from`: excluded

        assert_eq!(
            time_by_title(&conn, 500, 2000).expect("query"),
            [total(Some("code.exe"), None, 1000)]
        );
    }

    #[test]
    fn empty_range_returns_nothing() {
        let conn = open_in_memory().expect("db");
        seg(&conn, 0, 1000, "main", None, None);
        assert!(time_by_title(&conn, 2000, 3000).expect("query").is_empty());
        assert!(time_by_state(&conn, 2000, 3000).expect("query").is_empty());
    }

    #[test]
    fn splits_titles_by_state() {
        let conn = open_in_memory().expect("db");
        let code = upsert_app(&conn, "code.exe", None, 0).expect("app").0;
        let a = upsert_title(&conn, "a.rs").expect("title").0;
        seg_in(&conn, 0, 300, "main", "active", Some(code), Some(a));
        seg_in(&conn, 300, 500, "main", "afk", Some(code), Some(a));
        seg_in(&conn, 500, 550, "main", "away", None, None);

        assert_eq!(
            time_by_title(&conn, 0, 1000).expect("query"),
            [
                total_in(Some("code.exe"), Some("a.rs"), "active", 300),
                total_in(Some("code.exe"), Some("a.rs"), "afk", 200),
                total_in(None, None, "away", 50),
            ]
        );
    }

    #[test]
    fn totals_per_state_in_fixed_order_and_clipped() {
        let conn = open_in_memory().expect("db");
        let code = upsert_app(&conn, "code.exe", None, 0).expect("app").0;
        seg_in(&conn, 0, 1000, "main", "away", None, None); // clipped to 500..1000
        seg_in(&conn, 1000, 1400, "main", "afk", Some(code), None);
        seg_in(&conn, 1400, 1500, "main", "passive", Some(code), None);
        seg_in(&conn, 1500, 2500, "main", "active", Some(code), None); // clipped to ..2000
        seg_in(&conn, 1000, 2000, "bg_audio", "passive", Some(code), None); // not main

        assert_eq!(
            time_by_state(&conn, 500, 2000).expect("query"),
            [
                state_total("active", 500),
                state_total("passive", 100),
                state_total("afk", 400),
                state_total("away", 500),
            ]
        );
    }
}
