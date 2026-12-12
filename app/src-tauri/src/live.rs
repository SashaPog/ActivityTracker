//! Live UI updates (task 3.5.1): while a window is open, a `live` event every
//! second with the time not yet settled in the database, aggregated by
//! `tracker_core::stats::live_overlay` and privacy-filtered there (names
//! only, never titles; page URLs only while the dashboard shows Detailed,
//! task 4.10). No snapshots and no events while no window exists.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use chrono::{Local, TimeZone};
use rusqlite::Connection;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State as TauriState};
use tracker_core::collector::LiveSnapshot;
use tracker_core::model::{AwayReason, State};
use tracker_core::stats::{
    LiveBar, LiveBlocks, LiveDay, LiveNow, LiveOverlay, LiveRow, LiveTotals, NowLabel, StripState,
    live_overlay_with,
};

use crate::Tracker;
use crate::commands::{CommandError, RangeDto};
use crate::tray::MAIN_WINDOW;

/// The event name the UI listens to.
pub const LIVE_EVENT: &str = "live";
/// How often the event is sent while a window is open.
const PERIOD: Duration = Duration::from_secs(1);
/// How long to wait for the collector (busy only during a slow write).
const SNAPSHOT_TIMEOUT: Duration = Duration::from_millis(500);

/// Live time per state in ms; `pending_ms` is tentative used time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct LiveTotalsDto {
    pub active_ms: i64,
    pub passive_ms: i64,
    pub afk_ms: i64,
    pub pending_ms: i64,
    pub away_ms: i64,
    pub desktop_ms: i64,
}

impl From<LiveTotals> for LiveTotalsDto {
    fn from(t: LiveTotals) -> Self {
        Self {
            active_ms: t.active_ms,
            passive_ms: t.passive_ms,
            afk_ms: t.afk_ms,
            pending_ms: t.pending_ms,
            away_ms: t.away_ms,
            desktop_ms: t.desktop_ms,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct LiveBlocksDto {
    pub browser: LiveTotalsDto,
    pub games: LiveTotalsDto,
    pub apps: LiveTotalsDto,
}

impl From<LiveBlocks> for LiveBlocksDto {
    fn from(b: LiveBlocks) -> Self {
        Self {
            browser: b.browser.into(),
            games: b.games.into(),
            apps: b.apps.into(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct LiveBackgroundDto {
    pub watch_ms: i64,
    pub audio_ms: i64,
}

/// A live strip bar: the strip states plus `pending` (drawn greyed).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct LiveBarDto {
    pub start_ms: i64,
    pub end_ms: i64,
    pub state: &'static str,
}

impl From<LiveBar> for LiveBarDto {
    fn from(b: LiveBar) -> Self {
        let state = if b.pending {
            "pending"
        } else {
            match b.state {
                StripState::Active => "active",
                StripState::Passive => "passive",
                StripState::Afk => "afk",
                StripState::Away => "away",
                StripState::Desktop => "desktop",
            }
        };
        Self {
            start_ms: b.start_ms,
            end_ms: b.end_ms,
            state,
        }
    }
}

/// Live used time of a site (`key`: registrable domain) or page (`key`:
/// normalized URL); `current` is the one in front, whose row ticks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LiveRowDto {
    pub key: String,
    pub used_ms: i64,
    pub current: bool,
}

impl From<LiveRow> for LiveRowDto {
    fn from(r: LiveRow) -> Self {
        Self {
            key: r.key,
            used_ms: r.used_ms,
            current: r.current,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LiveDayDto {
    pub day: String,
    pub range: RangeDto,
    pub summary: LiveTotalsDto,
    pub blocks: LiveBlocksDto,
    /// Live time in the background layers (task 5.6.1).
    pub background: LiveBackgroundDto,
    pub bars: Vec<LiveBarDto>,
    /// Browser block sites with live time (task 4.10).
    pub sites: Vec<LiveRowDto>,
    /// Their pages, only while the dashboard shows Detailed.
    pub pages: Vec<LiveRowDto>,
}

impl From<LiveDay> for LiveDayDto {
    fn from(d: LiveDay) -> Self {
        Self {
            day: d.day.format("%Y-%m-%d").to_string(),
            range: d.range.into(),
            summary: d.summary.into(),
            blocks: d.blocks.into(),
            background: LiveBackgroundDto {
                watch_ms: d.background.watch_ms,
                audio_ms: d.background.audio_ms,
            },
            bars: d.bars.into_iter().map(Into::into).collect(),
            sites: d.sites.into_iter().map(Into::into).collect(),
            pages: d.pages.into_iter().map(Into::into).collect(),
        }
    }
}

/// What is in front, tagged by `type`; only names, never titles.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum NowLabelDto {
    App { name: String },
    Alias { name: String },
    Private,
    Desktop,
    Away { reason: &'static str },
}

impl From<NowLabel> for NowLabelDto {
    fn from(l: NowLabel) -> Self {
        match l {
            NowLabel::App(name) => NowLabelDto::App { name },
            NowLabel::Alias(name) => NowLabelDto::Alias { name },
            NowLabel::Private => NowLabelDto::Private,
            NowLabel::Desktop => NowLabelDto::Desktop,
            NowLabel::Away(r) => NowLabelDto::Away {
                reason: match r {
                    AwayReason::Lock => "lock",
                    AwayReason::Sleep => "sleep",
                    AwayReason::Shutdown => "shutdown",
                    AwayReason::Disconnect => "disconnect",
                    AwayReason::Unknown => "unknown",
                },
            },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LiveNowDto {
    pub label: NowLabelDto,
    /// The site with a browser in front (registrable domain, task 4.6.1).
    pub site: Option<String>,
    pub state: &'static str,
    pub since_ms: i64,
    /// Start of the shown pending time, if any.
    pub pending_since_ms: Option<i64>,
    /// The dashboard row in front (task 4.10.4): ids and domains only.
    pub row: Option<NowRowDto>,
    /// The page in front (URL), only while the dashboard shows Detailed.
    pub page: Option<String>,
}

/// A dashboard row: its block and its key as the UI keys top entries.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NowRowDto {
    pub block: &'static str,
    pub key: String,
}

impl From<LiveNow> for LiveNowDto {
    fn from(n: LiveNow) -> Self {
        Self {
            label: n.label.into(),
            site: n.site,
            state: match n.state {
                State::Active => "active",
                State::Passive => "passive",
                State::Afk => "afk",
                State::Away => "away",
            },
            since_ms: n.since_ms,
            pending_since_ms: n.pending_since_ms,
            row: n.row.map(|(block, key)| NowRowDto {
                block: match block {
                    tracker_core::stats::Block::Browser => "browser",
                    tracker_core::stats::Block::Games => "games",
                    tracker_core::stats::Block::Apps => "apps",
                },
                key,
            }),
            page: n.page,
        }
    }
}

/// The `live` event payload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LiveDto {
    /// Stored time before this is final: query stats with `until_ms` = this.
    pub settled_ms: i64,
    pub now_ms: i64,
    /// Live time from `settled_ms` on, per day.
    pub days: Vec<LiveDayDto>,
    pub now: Option<LiveNowDto>,
}

impl From<LiveOverlay> for LiveDto {
    fn from(o: LiveOverlay) -> Self {
        Self {
            settled_ms: o.settled_ms,
            now_ms: o.now_ms,
            days: o.days.into_iter().map(Into::into).collect(),
            now: o.now.map(Into::into),
        }
    }
}

/// Whether the dashboard shows Detailed, so the `live` event carries live
/// time per page (task 4.10). Reset when the window goes away.
#[derive(Debug, Default)]
pub struct LiveDetail(AtomicBool);

impl LiveDetail {
    fn get(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
    fn set(&self, on: bool) {
        self.0.store(on, Ordering::Relaxed);
    }
}

/// The dashboard shows Detailed (`on`) or not: page URLs are in the `live`
/// event only while it does.
#[tauri::command]
pub fn live_set_detail(detail: TauriState<'_, LiveDetail>, on: bool) {
    detail.set(on);
}

/// The `live` payload right now (task 4.10.1): the dashboard asks for it
/// when its window opens or gets the focus, so it shows the time not yet
/// saved at once instead of at the next event. `None` without a tracker.
#[tauri::command]
pub fn live_now(app: AppHandle) -> Option<LiveDto> {
    let tracker = app.try_state::<Tracker>()?;
    let snap = snapshot(&tracker);
    let pages = app.state::<LiveDetail>().get();
    let conn = tracker.reader.lock().ok()?;
    live_payload(&conn, snap.as_ref(), pages)
}

/// The payload for `snap`, with days in `tz` and the stored
/// `day_start_hour`; live time per page only with `pages`.
pub fn live_dto_in<Tz: TimeZone>(
    conn: &Connection,
    tz: &Tz,
    snap: &LiveSnapshot,
    pages: bool,
) -> Result<LiveDto, CommandError> {
    let hour = tracker_core::db::settings::day_start_hour(conn)?;
    Ok(live_overlay_with(conn, tz, hour, snap, pages)?.into())
}

/// The collector's snapshot, or `None` if it did not answer in time.
fn snapshot(tracker: &Tracker) -> Option<LiveSnapshot> {
    let rt = tracker.runtime.lock().ok()?;
    rt.as_ref()?.live_snapshot(SNAPSHOT_TIMEOUT)
}

/// One dashboard tick: the payload, or `None` when there is nothing to send.
fn live_payload(conn: &Connection, snap: Option<&LiveSnapshot>, pages: bool) -> Option<LiveDto> {
    match live_dto_in(conn, &Local, snap?, pages) {
        Ok(dto) => Some(dto),
        Err(e) => {
            tracing::warn!(error = %e, "live update failed");
            None
        }
    }
}

/// Starts the thread that, every second, sends the `live` event while the
/// dashboard is open, drives the overlay while it is on (§9.10), and checks
/// whether the pause changed. The overlay can wake it early. It logs when
/// dashboard updates start and stop, with the count.
pub fn spawn_emitter(app: AppHandle) {
    let (tx, rx) = mpsc::channel::<()>();
    app.state::<crate::overlay::Overlay>().set_waker(tx);
    let spawned = thread::Builder::new()
        .name("live-ui".into())
        .spawn(move || {
            let mut open = false;
            let mut sent: u64 = 0;
            loop {
                if let Err(mpsc::RecvTimeoutError::Disconnected) = rx.recv_timeout(PERIOD) {
                    thread::sleep(PERIOD);
                }
                // A timed pause ends in the sampler: tell the tray and UI.
                crate::tracking::sync(&app);
                let now_open = app.get_webview_window(MAIN_WINDOW).is_some();
                if now_open != open {
                    open = now_open;
                    if open {
                        tracing::info!("live updates started");
                    } else {
                        tracing::info!(sent, "live updates stopped: no window");
                        // A new window starts in Compact.
                        app.state::<LiveDetail>().set(false);
                    }
                    sent = 0;
                }
                let overlay = app.state::<crate::overlay::Overlay>().wants_ticks();
                if !open && !overlay {
                    continue;
                }
                let Some(tracker) = app.try_state::<Tracker>() else {
                    continue;
                };
                let snap = snapshot(&tracker);
                let (payload, prepared) = {
                    let Ok(conn) = tracker.reader.lock() else {
                        continue;
                    };
                    (
                        open.then(|| {
                            let pages = app.state::<LiveDetail>().get();
                            live_payload(&conn, snap.as_ref(), pages)
                        })
                        .flatten(),
                        overlay.then(|| crate::overlay::prepare(&app, snap.as_ref(), &conn)),
                    )
                };
                // The reader is released: window calls wait for the event
                // loop, which may be running a command that needs it.
                if let Some(dto) = payload
                    && app.emit_to(MAIN_WINDOW, LIVE_EVENT, dto).is_ok()
                {
                    sent += 1;
                }
                if let Some(p) = prepared {
                    crate::overlay::apply(&app, p);
                }
            }
        });
    if let Err(e) = spawned {
        tracing::error!(error = %e, "live updates unavailable");
    }
}

#[cfg(test)]
mod tests {
    use chrono::{FixedOffset, NaiveDate};
    use serde_json::json;
    use tracker_core::collector::{CurrentFocus, LivePiece};
    use tracker_core::model::{AppId, Layer, SampleKey, TitleId};

    use super::*;

    fn key(state: State, app: Option<i64>, private: bool) -> SampleKey {
        SampleKey {
            layer: Layer::Main,
            state,
            app_id: app.map(AppId),
            title_id: Some(TitleId(1)),
            url_id: None,
            site_id: None,
            alias_id: None,
            private,
            away_reason: None,
        }
    }

    #[test]
    fn payload_has_names_and_pending_but_no_titles() {
        let conn = tracker_core::db::open_in_memory().expect("db");
        let code = tracker_core::db::upsert_app(&conn, "code.exe", None, 0).expect("app");
        conn.execute("INSERT INTO titles (text) VALUES ('secret plan.docx')", [])
            .expect("title");
        let tz = FixedOffset::east_opt(2 * 3600).expect("offset");
        let d = tracker_core::stats::day_range(
            &tz,
            NaiveDate::from_ymd_opt(2026, 12, 9).expect("date"),
            4,
        )
        .expect("day");
        let t = d.from_ms + 3_600_000;
        let snap = LiveSnapshot {
            settled_ms: t,
            now_ms: t + 15_000,
            pieces: vec![
                LivePiece {
                    start_ms: t,
                    end_ms: t + 3000,
                    key: key(State::Active, Some(code.0), false),
                    pending: false,
                },
                LivePiece {
                    start_ms: t + 3000,
                    end_ms: t + 15_000,
                    key: key(State::Active, Some(code.0), true),
                    pending: true,
                },
            ],
            current: Some(CurrentFocus {
                key: key(State::Active, Some(code.0), true),
                since_ms: t + 3000,
            }),
            pending_since_ms: Some(t + 3000),
            session: None,
            bg_watch: Vec::new(),
            bg_audio: Vec::new(),
        };
        let dto = live_dto_in(&conn, &tz, &snap, true).expect("dto");
        let v = serde_json::to_value(&dto).expect("json");
        assert!(!v.to_string().contains("secret"), "no titles");
        assert!(
            !v.to_string().contains("code.exe"),
            "private time names no app"
        );
        assert_eq!(v["settled_ms"], json!(t));
        assert_eq!(
            v["now"],
            json!({
                "label": {"type": "private"},
                "site": null,
                "state": "active",
                "since_ms": t + 3000,
                "pending_since_ms": t + 3000,
                "row": {"block": "apps", "key": "private"},
                "page": null
            })
        );
        assert_eq!(v["days"][0]["day"], json!("2026-12-09"));
        assert_eq!(
            v["days"][0]["summary"],
            json!({"active_ms": 3000, "passive_ms": 0, "afk_ms": 0,
                   "pending_ms": 12_000, "away_ms": 0, "desktop_ms": 0})
        );
        assert_eq!(
            v["days"][0]["bars"],
            json!([
                {"start_ms": t, "end_ms": t + 3000, "state": "active"},
                {"start_ms": t + 3000, "end_ms": t + 15_000, "state": "pending"}
            ])
        );
        assert_eq!(v["days"][0]["blocks"]["apps"]["pending_ms"], json!(12_000));
        // Not a browser: no live sites or pages.
        assert_eq!(v["days"][0]["sites"], json!([]));
        assert_eq!(v["days"][0]["pages"], json!([]));
    }
}
