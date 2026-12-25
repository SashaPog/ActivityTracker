//! The day rail of the Ledger layout (SPEC §9.1): the day as stretches, each
//! with what it held, and the background beside them.
//!
//! A stretch is a run of one owner of the time. A run under 30 minutes joins
//! the stretch before it; a break (away, or nothing recorded) ends a stretch.

use std::collections::HashMap;

use rusqlite::{Connection, params};
use tracker_base::model::Layer;
use tracker_store::Result;

use super::TimeRange;
use super::counted::{WHO, WHO_ID, counted};
use super::top::{TopKey, named};

/// A run shorter than this joins the stretch before it.
const MIN_STRETCH_MS: i64 = 30 * 60_000;
/// Nothing recorded for longer than this is a break.
const BREAK_MS: i64 = 5 * 60_000;
/// Background spans of one layer this close are drawn as one.
const SPAN_GAP_MS: i64 = 60_000;

/// What one stretch held of one owner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RailItem {
    pub key: TopKey,
    /// As in the top lists; `None` for private time and no site.
    pub name: Option<String>,
    pub used_ms: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stretch {
    pub start_ms: i64,
    pub end_ms: i64,
    /// Most used first.
    pub items: Vec<RailItem>,
}

/// Time something played beside the window in front.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BackgroundSpan {
    pub start_ms: i64,
    pub end_ms: i64,
    /// A video that can be seen, else sound only.
    pub watched: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rail {
    pub stretches: Vec<Stretch>,
    pub background: Vec<BackgroundSpan>,
}

/// One piece of the `main` layer, in time order.
#[derive(Debug, Clone)]
enum Piece {
    Away,
    /// Nobody's time: it neither joins a stretch nor breaks one.
    Desktop {
        from_ms: i64,
        to_ms: i64,
    },
    Used {
        from_ms: i64,
        to_ms: i64,
        key: TopKey,
        name: Option<String>,
    },
}

/// Consecutive used time of one owner.
struct Run {
    from_ms: i64,
    to_ms: i64,
    used_ms: i64,
    key: TopKey,
    name: Option<String>,
    /// A break lies between it and the run before.
    after_break: bool,
}

fn runs(pieces: Vec<Piece>) -> Vec<Run> {
    let mut out: Vec<Run> = Vec::new();
    let mut recorded_to = None;
    let mut broken = true;
    for piece in pieces {
        let (from_ms, to_ms, owner) = match piece {
            Piece::Away => {
                broken = true;
                recorded_to = None;
                continue;
            }
            Piece::Desktop { from_ms, to_ms } => (from_ms, to_ms, None),
            Piece::Used {
                from_ms,
                to_ms,
                key,
                name,
            } => (from_ms, to_ms, Some((key, name))),
        };
        broken |= recorded_to.is_some_and(|end| from_ms - end > BREAK_MS);
        recorded_to = Some(to_ms);
        let Some((key, name)) = owner else { continue };
        match out.last_mut() {
            Some(run) if !broken && run.key == key => {
                run.to_ms = to_ms;
                run.used_ms += to_ms - from_ms;
            }
            _ => out.push(Run {
                from_ms,
                to_ms,
                used_ms: to_ms - from_ms,
                key,
                name,
                after_break: broken,
            }),
        }
        broken = false;
    }
    out
}

/// A stretch being built: its owner is that of its first run.
struct Open {
    owner: TopKey,
    start_ms: i64,
    end_ms: i64,
    items: HashMap<TopKey, RailItem>,
}

impl Open {
    fn add(&mut self, run: Run) {
        self.end_ms = run.to_ms;
        let item = self.items.entry(run.key.clone()).or_insert(RailItem {
            key: run.key,
            name: run.name,
            used_ms: 0,
        });
        item.used_ms += run.used_ms;
    }

    fn close(self) -> Stretch {
        let mut items: Vec<RailItem> = self.items.into_values().collect();
        items.sort_by(|a, b| {
            b.used_ms
                .cmp(&a.used_ms)
                .then_with(|| a.key.id().cmp(&b.key.id()))
        });
        Stretch {
            start_ms: self.start_ms,
            end_ms: self.end_ms,
            items,
        }
    }
}

fn stretches(pieces: Vec<Piece>) -> Vec<Stretch> {
    let mut out: Vec<Open> = Vec::new();
    for run in runs(pieces) {
        let joins = |last: &Open| {
            !run.after_break && (last.owner == run.key || run.used_ms < MIN_STRETCH_MS)
        };
        match out.last_mut() {
            Some(last) if joins(last) => last.add(run),
            _ => {
                let mut open = Open {
                    owner: run.key.clone(),
                    start_ms: run.from_ms,
                    end_ms: run.to_ms,
                    items: HashMap::new(),
                };
                open.add(run);
                out.push(open);
            }
        }
    }
    out.into_iter().map(Open::close).collect()
}

fn pieces(conn: &Connection, range: TimeRange) -> Result<Vec<Piece>> {
    let sql = format!(
        "WITH {}, w AS ( \
           SELECT c.from_ms, c.to_ms, c.state = 'away' AS away, c.nobody, \
                  {WHO} AS who, {WHO_ID} AS who_id \
           FROM counted c LEFT JOIN apps a ON a.id = c.app_id) \
         SELECT w.from_ms, w.to_ms, w.away, w.nobody, w.who, w.who_id, \
                CASE w.who WHEN 'alias' THEN al.name WHEN 'site' THEN si.domain \
                           WHEN 'app' THEN coalesce(a.display_name, a.exe_name) END \
         FROM w LEFT JOIN aliases al ON al.id = w.who_id \
                LEFT JOIN sites si ON si.id = w.who_id LEFT JOIN apps a ON a.id = w.who_id \
         ORDER BY w.from_ms, w.to_ms",
        counted(Layer::Main)
    );
    let mut stmt = conn.prepare_cached(&sql)?;
    let mut rows = stmt.query(params![range.from_ms, range.to_ms])?;
    let mut out = Vec::new();
    while let Some(r) = rows.next()? {
        let (from_ms, to_ms) = (r.get(0)?, r.get(1)?);
        let (away, nobody): (bool, bool) = (r.get(2)?, r.get(3)?);
        out.push(if away {
            Piece::Away
        } else if nobody {
            Piece::Desktop { from_ms, to_ms }
        } else {
            let who: String = r.get(4)?;
            let (key, name) = named(&who, r.get(5)?, r.get(6)?)?;
            Piece::Used {
                from_ms,
                to_ms,
                key,
                name,
            }
        });
    }
    Ok(out)
}

fn spans(
    conn: &Connection,
    range: TimeRange,
    layer: Layer,
    out: &mut Vec<BackgroundSpan>,
) -> Result<()> {
    let sql = format!(
        "WITH {} SELECT c.from_ms, c.to_ms FROM counted c ORDER BY c.from_ms",
        counted(layer)
    );
    let watched = layer == Layer::BgWatch;
    let mut stmt = conn.prepare_cached(&sql)?;
    let mut rows = stmt.query(params![range.from_ms, range.to_ms])?;
    while let Some(r) = rows.next()? {
        let (start_ms, end_ms): (i64, i64) = (r.get(0)?, r.get(1)?);
        match out.last_mut() {
            Some(last) if last.watched == watched && start_ms - last.end_ms <= SPAN_GAP_MS => {
                last.end_ms = last.end_ms.max(end_ms);
            }
            _ => out.push(BackgroundSpan {
                start_ms,
                end_ms,
                watched,
            }),
        }
    }
    Ok(())
}

/// The rail of `range` (normally one day).
pub fn day_rail(conn: &Connection, range: TimeRange) -> Result<Rail> {
    let mut background = Vec::new();
    spans(conn, range, Layer::BgAudio, &mut background)?;
    spans(conn, range, Layer::BgWatch, &mut background)?;
    Ok(Rail {
        stretches: stretches(pieces(conn, range)?),
        background,
    })
}

#[cfg(test)]
mod tests;
