//! What widget D shows (SPEC §9.10, task 7.12). The overlay crate knows no
//! categories, so they are asked for here.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use jiff::tz::TimeZone;
use rusqlite::Connection;
use tauri::{AppHandle, Manager};
use tracker_base::live::LiveSnapshot;
use tracker_base::modules::ModuleId;
use tracker_categories::{self as categories, Tree};
use tracker_overlay::table::TOP_CATEGORIES;
use tracker_overlay::{CategoryBar, OverlayData};
use tracker_stats::TodayParts;

use super::{Overlay, lock};
use crate::Tracker;

/// New activities get their categories this often.
const RESOLVE_EVERY_S: u64 = 10;

fn wanted(app: &AppHandle) -> bool {
    let on = lock(&app.state::<Overlay>().inner)
        .settings
        .widgets
        .get("categories")
        .is_some_and(|w| w.on);
    on && crate::modules::require(app, ModuleId::Categories).is_ok()
}

/// Gives what is new its category. Needs the writer, so the emitter calls it
/// before it takes its reader.
pub fn resolve_new(app: &AppHandle) {
    static LAST_S: AtomicU64 = AtomicU64::new(0);
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    if !wanted(app) || now.abs_diff(LAST_S.load(Ordering::Relaxed)) < RESOLVE_EVERY_S {
        return;
    }
    LAST_S.store(now, Ordering::Relaxed);
    let Some(tracker) = app.try_state::<Tracker>() else {
        return;
    };
    let updated = tracker
        .writer()
        .map_err(|e| e.to_string())
        .and_then(|mut conn| categories::update(&mut conn).map_err(|e| e.to_string()));
    if let Err(e) = updated {
        tracing::warn!(error = %e, "overlay categories not resolved");
    }
}

fn top(
    conn: &Connection,
    range: tracker_stats::TimeRange,
) -> tracker_store::Result<Vec<CategoryBar>> {
    let shares = categories::shares(conn, range)?;
    let rows = categories::top(&shares, &Tree::load(conn)?.categories, TOP_CATEGORIES);
    Ok(rows
        .into_iter()
        .map(|r| CategoryBar {
            name: r.name,
            color: r.color,
            ms: r.ms,
            share: r.share,
        })
        .collect())
}

/// Puts today's top categories into `data`, from stored time.
pub fn fill(app: &AppHandle, snap: &LiveSnapshot, conn: &Connection, data: &mut OverlayData) {
    if !wanted(app) {
        return;
    }
    let rows = TodayParts::at(conn, &TimeZone::system(), snap.now_ms, Some(snap)).and_then(|t| {
        let cache = &app.state::<Overlay>().stored;
        lock(cache).categories(t.stored, || top(conn, t.stored))
    });
    match rows {
        Ok(rows) => data.categories = rows,
        Err(e) => tracing::warn!(error = %e, "overlay categories not read"),
    }
}
