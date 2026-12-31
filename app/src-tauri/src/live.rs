//! Live UI updates (task 3.5.1): while a window is open, a `live` event every
//! second with the time not yet settled in the database, aggregated by
//! `tracker_stats::live_overlay` and privacy-filtered there (names
//! only; page URLs and window titles only while the dashboard shows Detailed,
//! tasks 4.10, F.1.1). No snapshots and no events while no window exists.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use jiff::tz::TimeZone;
use rusqlite::Connection;
use tauri::{AppHandle, Emitter, Manager};
use tracker_base::live::LiveSnapshot;
use tracker_stats::{LiveSplit, live_overlay_with};

use crate::Tracker;
use crate::commands::{CmdResult, CommandError, blocking};
use crate::lock;
use crate::tray::MAIN_WINDOW;

mod dto;

pub use dto::{LiveDto, NowLabelDto};

/// The event name the UI listens to.
pub const LIVE_EVENT: &str = "live";
/// How often the event is sent while a window is open.
const PERIOD: Duration = Duration::from_secs(1);

/// Whether the dashboard shows Detailed, so the `live` event carries live
/// time per page (task 4.10). Reset when the window goes away.
#[derive(Debug, Default)]
pub struct LiveDetail(AtomicBool);

impl LiveDetail {
    fn split(&self) -> LiveSplit {
        if self.0.load(Ordering::Relaxed) {
            LiveSplit::Pages
        } else {
            LiveSplit::Sites
        }
    }
    fn set(&self, on: bool) {
        self.0.store(on, Ordering::Relaxed);
    }
}

/// The dashboard shows Detailed (`on`) or not: page URLs and window titles
/// are in the `live` event only while it does.
#[tauri::command(async)]
pub fn live_set_detail(app: AppHandle, on: bool) {
    app.state::<LiveDetail>().set(on);
}

/// "Record again now" for a clock behind stored time (task F.1.5).
#[tauri::command]
pub async fn record_again(app: AppHandle) -> CmdResult<()> {
    blocking(app, |app| app.state::<Tracker>().record_again()).await
}

/// The `live` payload right now (task 4.10.1): the dashboard asks for it
/// when its window opens or gets the focus, so it shows the time not yet
/// saved at once instead of at the next event. `None` without a tracker.
#[tauri::command]
pub async fn live_now(app: AppHandle) -> CmdResult<Option<LiveDto>> {
    blocking(app, |app| {
        let tracker = app.state::<Tracker>();
        let snap = tracker.snapshot();
        let conn = tracker.live_reader()?;
        Ok(dashboard_payload(app, &conn, snap.as_ref()))
    })
    .await
}

/// The payload for `snap`, with days in `tz` and the stored
/// `day_start_hour`; live time per page only if `split` asks for it.
pub fn live_dto_in(
    conn: &Connection,
    tz: &TimeZone,
    snap: &LiveSnapshot,
    split: LiveSplit,
) -> Result<LiveDto, CommandError> {
    let hour = tracker_store::settings::DAY_START_HOUR.read(conn)?;
    Ok(live_overlay_with(conn, tz, hour, snap, split)?.into())
}

/// [`live_payload`] as the dashboard may see it now (SPEC §6.5).
fn dashboard_payload(
    app: &AppHandle,
    conn: &Connection,
    snap: Option<&LiveSnapshot>,
) -> Option<LiveDto> {
    let detail = lock::detail_allowed(app, conn).unwrap_or(false);
    let split = if detail {
        app.state::<LiveDetail>().split()
    } else {
        LiveSplit::Sites
    };
    let _revealed = lock::reveal_if_allowed(app, conn);
    live_payload(conn, snap, split)
}

/// One dashboard tick: the payload, or `None` when there is nothing to send.
fn live_payload(
    conn: &Connection,
    snap: Option<&LiveSnapshot>,
    split: LiveSplit,
) -> Option<LiveDto> {
    match live_dto_in(conn, &TimeZone::system(), snap?, split) {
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
                let snap = tracker.snapshot();
                if overlay {
                    crate::overlay::categories::resolve_new(&app);
                }
                let (payload, prepared) = {
                    let Ok(conn) = tracker.live_reader() else {
                        continue;
                    };
                    (
                        open.then(|| dashboard_payload(&app, &conn, snap.as_ref()))
                            .flatten(),
                        overlay.then(|| crate::overlay::prepare(&app, snap.as_ref(), &conn)),
                    )
                };
                // The reader is released: window calls wait for the event loop.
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
    use jiff::civil::date;
    use jiff::tz::Offset;
    use jiff::tz::TimeZone;
    use serde_json::json;
    use tracker_base::live::{CurrentFocus, LivePiece};
    use tracker_base::model::{AppId, Layer, SampleKey, State, TitleId};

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
            addr_hash: None,
            kept_id: None,
            private,
            away_reason: None,
        }
    }

    #[test]
    fn payload_has_titles_only_for_detailed_and_never_of_private_time() {
        let conn = tracker_store::open_in_memory().expect("db");
        let code = tracker_store::upsert_app(&conn, "code.exe", None, 0).expect("app");
        conn.execute("INSERT INTO titles (text) VALUES ('secret plan.docx')", [])
            .expect("title");
        let tz = TimeZone::fixed(Offset::constant(2));
        let d = tracker_stats::day_range(&tz, date(2026, 12, 9), 4).expect("day");
        let t = d.from_ms + 3_600_000;
        let snap = LiveSnapshot {
            trouble: None,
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
            playing: Vec::new(),
        };
        let json_of = |split| {
            let dto = live_dto_in(&conn, &tz, &snap, split).expect("dto");
            serde_json::to_value(&dto).expect("json")
        };
        let v = json_of(LiveSplit::Sites);
        assert!(!v.to_string().contains("secret"), "no titles");
        let of = |i: usize| &v["days"][0]["pieces"][i];
        assert_eq!(of(0)["value"], json!("code.exe"));
        assert_eq!(of(0)["state"], json!("active"));
        assert_eq!(
            [&of(1)["kind"], &of(1)["value"], &of(1)["state"]],
            ["private", "", "pending"],
            "private time names no app"
        );
        assert!(
            !v["now"].to_string().contains("code.exe"),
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
                "page": null,
                "playing": []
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
        assert_eq!(v["days"][0]["children"], json!([]));
        // Detailed asks for the titles: those of the 3 s under the app's own
        // name, none of the private time.
        assert_eq!(
            json_of(LiveSplit::Pages)["days"][0]["children"],
            json!([{"block": "apps", "parent": format!("app:{}", code.0), "url": null,
                    "title": "secret plan.docx", "used_ms": 3000}])
        );
    }
}
