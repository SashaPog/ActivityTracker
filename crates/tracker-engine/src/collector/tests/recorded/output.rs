//! What a day stored and showed, as text with names instead of ids, and
//! fingerprints of it.

use std::collections::HashMap;
use std::fmt::Write as _;

use rusqlite::Connection;
use tracker_base::live::LiveSnapshot;
use tracker_base::model::SampleKey;

use super::super::T0;

/// FNV-1a, 64 bit: the same on every PC and with every compiler.
pub struct Fingerprint(pub u64);

impl Fingerprint {
    pub fn new() -> Self {
        Self(0xCBF2_9CE4_8422_2325)
    }

    pub fn add(&mut self, text: &str) {
        for byte in text.bytes().chain(*b"\n") {
            self.0 = (self.0 ^ u64::from(byte)).wrapping_mul(0x0100_0000_01B3);
        }
    }
}

/// Milliseconds since the start of the day.
fn at(ms: i64) -> String {
    if ms == i64::MIN {
        "never".into()
    } else {
        (ms - T0).to_string()
    }
}

/// The names behind the ids of a snapshot. Ids are handed out in the order
/// names are first stored, which a new collector may change.
#[derive(Default)]
pub struct Names(HashMap<(&'static str, i64), String>);

impl Names {
    fn get(&mut self, db: &Connection, column: &'static str, id: Option<i64>) -> &str {
        let Some(id) = id else { return "-" };
        self.0.entry((column, id)).or_insert_with(|| {
            let (column, table) = column.split_once(' ').expect("column and table");
            let sql = format!("SELECT {column} FROM {table} WHERE id = ?1");
            db.query_row(&sql, [id], |r| r.get(0))
                .expect("a stored name")
        })
    }

    fn key(&mut self, db: &Connection, key: &SampleKey) -> String {
        let mut text = key.state.as_str().to_owned();
        for (column, id) in [
            ("exe_name apps", key.app_id.map(|i| i.0)),
            ("text titles", key.title_id.map(|i| i.0)),
            ("domain sites", key.site_id.map(|i| i.0)),
            ("url urls", key.url_id.map(|i| i.0)),
        ] {
            let _ = write!(text, "|{}", self.get(db, column, id));
        }
        if let Some(reason) = key.away_reason {
            let _ = write!(text, "|{}", reason.as_str());
        }
        if key.private {
            text.push_str("|private");
        }
        text
    }

    pub fn snapshot(&mut self, db: &Connection, s: &LiveSnapshot) -> String {
        let mut text = format!("  live {}..{}", at(s.settled_ms), at(s.now_ms));
        if let Some(since) = s.pending_since_ms {
            let _ = write!(text, " pending {}", at(since));
        }
        if let Some(c) = &s.current {
            let _ = write!(text, " now {} {}", at(c.since_ms), self.key(db, &c.key));
        }
        if let Some(session) = &s.session {
            let _ = write!(text, " session {}", at(session.start_ms));
            for b in &session.breaks {
                let _ = write!(text, ",{}+{}", at(b.start_ms), b.gap_ms);
            }
        }
        for p in &s.pieces {
            let mark = if p.pending { "?" } else { "" };
            let (start, end) = (at(p.start_ms), at(p.end_ms));
            let _ = write!(text, " [{start}..{end}{mark} {}]", self.key(db, &p.key));
        }
        for (name, spans) in [("watch", &s.bg_watch), ("audio", &s.bg_audio)] {
            for &(start, end) in spans {
                let _ = write!(text, " {name} {}..{}", at(start), at(end));
            }
        }
        text
    }
}

/// A row of `segments` with its names.
pub struct StoredRow {
    pub layer: String,
    pub start_ms: i64,
    pub end_ms: i64,
    pub state: String,
    pub passive_reason: i64,
    pub away_reason: Option<String>,
    pub private: bool,
    pub app: Option<String>,
    pub title: Option<String>,
    pub site: Option<String>,
    pub url: Option<String>,
}

impl StoredRow {
    pub fn text(&self) -> String {
        let name = |n: &Option<String>| n.clone().unwrap_or_else(|| "-".into());
        let mut text = format!(
            "  {} {}..{} {}",
            self.layer,
            at(self.start_ms),
            at(self.end_ms),
            self.state
        );
        for n in [&self.app, &self.title, &self.site, &self.url] {
            let _ = write!(text, "|{}", name(n));
        }
        if let Some(reason) = &self.away_reason {
            let _ = write!(text, "|{reason}");
        }
        if self.passive_reason != 0 {
            let _ = write!(text, "|{}", self.passive_reason);
        }
        if self.private {
            text.push_str("|private");
        }
        text
    }
}

/// Every stored row, by layer and time.
pub fn rows(db: &Connection) -> Vec<StoredRow> {
    let mut stmt = db
        .prepare(
            "SELECT s.layer, s.start_ms, s.end_ms, s.state, s.passive_reason, s.away_reason, \
             s.private, a.exe_name, t.text, si.domain, u.url FROM segments s \
             LEFT JOIN apps a ON a.id = s.app_id LEFT JOIN titles t ON t.id = s.title_id \
             LEFT JOIN sites si ON si.id = s.site_id LEFT JOIN urls u ON u.id = s.url_id",
        )
        .expect("prepare");
    let mut rows: Vec<StoredRow> = stmt
        .query_map([], |r| {
            Ok(StoredRow {
                layer: r.get(0)?,
                start_ms: r.get(1)?,
                end_ms: r.get(2)?,
                state: r.get(3)?,
                passive_reason: r.get(4)?,
                away_reason: r.get(5)?,
                private: r.get(6)?,
                app: r.get(7)?,
                title: r.get(8)?,
                site: r.get(9)?,
                url: r.get(10)?,
            })
        })
        .expect("query")
        .collect::<rusqlite::Result<_>>()
        .expect("rows");
    // Not by id: two empty segments at one moment have no order.
    rows.sort_by_cached_key(|r| (r.layer.clone(), r.start_ms, r.end_ms, r.text()));
    rows
}

/// Every name in the database, used by a segment or not: a title that must
/// not be stored shows up here.
pub fn dictionary(db: &Connection) -> Vec<String> {
    let mut stmt = db
        .prepare(
            "SELECT 'app ' || exe_name || '|' || ifnull(exe_path, '-') || '|' \
             || ifnull(display_name, '-') || '|' || kind || '|' || (first_seen_ms - ?1) FROM apps \
             UNION ALL SELECT 'title ' || text FROM titles \
             UNION ALL SELECT 'site ' || domain FROM sites \
             UNION ALL SELECT 'url ' || url FROM urls ORDER BY 1",
        )
        .expect("prepare");
    stmt.query_map([T0], |r| r.get(0))
        .expect("query")
        .collect::<rusqlite::Result<_>>()
        .expect("names")
}

/// Seconds per state of `main` and per background layer.
pub fn totals(rows: &[StoredRow]) -> String {
    let mut text = String::new();
    for (name, layer, state) in [
        ("active", "main", "active"),
        ("passive", "main", "passive"),
        ("afk", "main", "afk"),
        ("away", "main", "away"),
        ("watch", "bg_watch", "passive"),
        ("audio", "bg_audio", "passive"),
    ] {
        let of = rows.iter().filter(|r| r.layer == layer && r.state == state);
        let ms: i64 = of.map(|r| r.end_ms - r.start_ms).sum();
        let _ = write!(text, " {name} {}", ms / 1000);
    }
    text
}
