//! Tray icon, menu and dashboard window lifecycle (SPEC §9.1, §9.8).
//!
//! Closing the dashboard destroys its WebView; the app keeps running in the
//! tray and the window is recreated from the config on "Open dashboard".
//! The tooltip ("Today: 5 h 12 min used · now: …") is refreshed when the
//! pointer enters the icon, from the privacy-filtered live snapshot.

use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use chrono::{Local, TimeZone};
use rusqlite::Connection;
use tauri::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, WebviewWindowBuilder};
use tracker_core::collector::LiveSnapshot;
use tracker_core::stats::{self, NowLabel, live_overlay};

use crate::Tracker;
use crate::commands::{CommandError, clip_until};

/// The dashboard window's label (the first window in `tauri.conf.json`).
pub const MAIN_WINDOW: &str = "main";
const TRAY_ID: &str = "tray";
/// Tooltip shown before the first refresh, or when stats are unavailable.
const APP_NAME: &str = "Activity Tracker";
/// Windows truncates tray tooltips to 127 UTF-16 units.
const TOOLTIP_MAX_CHARS: usize = 120;
/// How long to wait for the collector (busy only during a slow write).
const SNAPSHOT_TIMEOUT: Duration = Duration::from_millis(500);

mod id {
    pub const OPEN: &str = "open";
    pub const PAUSE_15: &str = "pause_15";
    pub const PAUSE_30: &str = "pause_30";
    pub const PAUSE_60: &str = "pause_60";
    pub const PAUSE_UNTIL_RESUMED: &str = "pause_until_resumed";
    pub const RESUME: &str = "resume";
    pub const QUIT: &str = "quit";
}

/// Creates the tray icon with its menu. Pause and Resume are shown disabled
/// until pausing exists (task 3.7).
pub fn create(app: &AppHandle) -> tauri::Result<TrayIcon> {
    let open = MenuItem::with_id(app, id::OPEN, "Open dashboard", true, None::<&str>)?;
    let pause = Submenu::with_id_and_items(
        app,
        "pause",
        "Pause",
        false,
        &[
            &MenuItem::with_id(app, id::PAUSE_15, "15 min", true, None::<&str>)?,
            &MenuItem::with_id(app, id::PAUSE_30, "30 min", true, None::<&str>)?,
            &MenuItem::with_id(app, id::PAUSE_60, "1 h", true, None::<&str>)?,
            &MenuItem::with_id(
                app,
                id::PAUSE_UNTIL_RESUMED,
                "Until resumed",
                true,
                None::<&str>,
            )?,
        ],
    )?;
    let resume = MenuItem::with_id(app, id::RESUME, "Resume", false, None::<&str>)?;
    let quit = MenuItem::with_id(app, id::QUIT, "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(
        app,
        &[
            &open,
            &PredefinedMenuItem::separator(app)?,
            &pause,
            &resume,
            &PredefinedMenuItem::separator(app)?,
            &quit,
        ],
    )?;

    let mut builder = TrayIconBuilder::with_id(TRAY_ID)
        .tooltip(APP_NAME)
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(on_menu_event)
        .on_tray_icon_event(on_tray_event);
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)
}

fn on_menu_event(app: &AppHandle, event: MenuEvent) {
    match event.id().as_ref() {
        id::OPEN => open_dashboard(app),
        // `exit` lets `RunEvent::Exit` stop the tracker and flush.
        id::QUIT => app.exit(0),
        _ => {}
    }
}

fn on_tray_event(tray: &TrayIcon, event: TrayIconEvent) {
    match event {
        TrayIconEvent::Click {
            button: MouseButton::Left,
            button_state: MouseButtonState::Up,
            ..
        }
        | TrayIconEvent::DoubleClick {
            button: MouseButton::Left,
            ..
        } => open_dashboard(tray.app_handle()),
        TrayIconEvent::Enter { .. } => refresh_tooltip(tray.app_handle()),
        _ => {}
    }
}

/// Shows and focuses the dashboard, creating it if it was closed. Also used
/// for a second launch (single instance).
pub fn open_dashboard(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN_WINDOW) {
        // Best effort: a failure here leaves the window as it was.
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
        return;
    }
    let Some(config) = app
        .config()
        .app
        .windows
        .iter()
        .find(|w| w.label == MAIN_WINDOW)
    else {
        tracing::error!("no dashboard window in the config");
        return;
    };
    match WebviewWindowBuilder::from_config(app, config).and_then(|b| b.build()) {
        Ok(window) => {
            let _ = window.set_focus();
            tracing::info!("dashboard opened");
        }
        Err(e) => tracing::error!(error = %e, "dashboard window failed"),
    }
}

/// Set while a tooltip refresh runs, so hovering does not pile them up.
static REFRESHING: AtomicBool = AtomicBool::new(false);

/// Recomputes the tooltip off the event loop (the snapshot may wait).
fn refresh_tooltip(app: &AppHandle) {
    if REFRESHING.swap(true, Ordering::AcqRel) {
        return;
    }
    let app = app.clone();
    let spawned = thread::Builder::new()
        .name("tray-tooltip".into())
        .spawn(move || {
            let text = tooltip_now(&app);
            if let Some(tray) = app.tray_by_id(TRAY_ID)
                && let Err(e) = tray.set_tooltip(Some(text))
            {
                tracing::warn!(error = %e, "tray tooltip not set");
            }
            REFRESHING.store(false, Ordering::Release);
        });
    if spawned.is_err() {
        REFRESHING.store(false, Ordering::Release);
    }
}

fn tooltip_now(app: &AppHandle) -> String {
    let Some(tracker) = app.try_state::<Tracker>() else {
        return APP_NAME.to_owned();
    };
    let snap = tracker
        .runtime
        .lock()
        .ok()
        .and_then(|rt| rt.as_ref()?.live_snapshot(SNAPSHOT_TIMEOUT));
    let now_ms = chrono::Utc::now().timestamp_millis();
    let result = match tracker.reader.lock() {
        Ok(conn) => tooltip_in(&conn, &Local, snap.as_ref(), now_ms),
        Err(_) => return APP_NAME.to_owned(),
    };
    match result {
        Ok(text) => text,
        Err(e) => {
            tracing::warn!(error = %e, "tray tooltip failed");
            APP_NAME.to_owned()
        }
    }
}

/// The tooltip for "today" in `tz`: stored used time up to the snapshot's
/// settled point plus the live (incl. pending) used time after it. Without
/// a snapshot (tracker not running) only stored time counts.
pub fn tooltip_in<Tz: TimeZone>(
    conn: &Connection,
    tz: &Tz,
    snap: Option<&LiveSnapshot>,
    now_ms: i64,
) -> Result<String, CommandError> {
    let hour = tracker_core::db::settings::day_start_hour(conn)?;
    let now_ms = snap.map_or(now_ms, |s| s.now_ms);
    let day = stats::day_of(tz, now_ms, hour)?;
    let range = stats::day_range(tz, day, hour)?;
    let settled = snap.map_or(now_ms, |s| s.settled_ms);
    let mut used = stats::stats_summary(conn, clip_until(range, Some(settled)))?.used_ms();
    let mut now = None;
    if let Some(snap) = snap {
        let overlay = live_overlay(conn, tz, hour, snap)?;
        if let Some(today) = overlay.days.iter().find(|d| d.day == day) {
            let t = &today.summary;
            used += t.active_ms + t.passive_ms + t.afk_ms + t.pending_ms;
        }
        now = overlay.now.map(|n| n.label);
    }
    Ok(tooltip_text(used, now.as_ref()))
}

/// "Today: 5 h 12 min used · now: Chrome". Names only, never titles.
pub fn tooltip_text(used_ms: i64, now: Option<&NowLabel>) -> String {
    let mut text = format!("Today: {} used", format_duration(used_ms));
    if let Some(label) = now {
        let name = match label {
            NowLabel::App(name) | NowLabel::Alias(name) => name.as_str(),
            NowLabel::Private => "Private time",
            NowLabel::Desktop => "Desktop",
            NowLabel::Away(_) => "Away",
        };
        text.push_str(" · now: ");
        text.push_str(name);
    }
    if text.chars().count() > TOOLTIP_MAX_CHARS {
        text = text.chars().take(TOOLTIP_MAX_CHARS - 1).collect();
        text.push('…');
    }
    text
}

/// Same format as the UI's `formatDuration`: "42 s", "12 min", "5 h 12 min".
fn format_duration(ms: i64) -> String {
    let total_s = ms.max(0) / 1000;
    if total_s < 60 {
        return format!("{total_s} s");
    }
    let (h, min) = (total_s / 3600, (total_s % 3600) / 60);
    if h > 0 {
        format!("{h} h {min} min")
    } else {
        format!("{min} min")
    }
}

#[cfg(test)]
mod tests {
    use chrono::{FixedOffset, NaiveDate};
    use tracker_core::collector::{CurrentFocus, LivePiece};
    use tracker_core::model::{AppId, AwayReason, Layer, SampleKey, State};

    use super::*;

    #[test]
    fn duration_matches_ui_format() {
        assert_eq!(format_duration(-5), "0 s");
        assert_eq!(format_duration(42_999), "42 s");
        assert_eq!(format_duration(60_000), "1 min");
        assert_eq!(format_duration(12 * 60_000 + 59_000), "12 min");
        assert_eq!(format_duration((5 * 60 + 12) * 60_000), "5 h 12 min");
        assert_eq!(format_duration(3_600_000), "1 h 0 min");
    }

    #[test]
    fn text_names_the_current_label() {
        let used = (5 * 60 + 12) * 60_000;
        assert_eq!(tooltip_text(used, None), "Today: 5 h 12 min used");
        let cases = [
            (NowLabel::App("Chrome".into()), "Chrome"),
            (NowLabel::Alias("Work".into()), "Work"),
            (NowLabel::Private, "Private time"),
            (NowLabel::Desktop, "Desktop"),
            (NowLabel::Away(AwayReason::Lock), "Away"),
        ];
        for (label, name) in cases {
            assert_eq!(
                tooltip_text(used, Some(&label)),
                format!("Today: 5 h 12 min used · now: {name}")
            );
        }
    }

    #[test]
    fn long_names_are_cut_to_the_tooltip_limit() {
        let text = tooltip_text(0, Some(&NowLabel::Alias("x".repeat(300))));
        assert_eq!(text.chars().count(), TOOLTIP_MAX_CHARS);
        assert!(text.ends_with('…'));
    }

    fn key(state: State, app: Option<AppId>, private: bool) -> SampleKey {
        SampleKey {
            layer: Layer::Main,
            state,
            app_id: app,
            title_id: None,
            url_id: None,
            alias_id: None,
            private,
            away_reason: None,
        }
    }

    #[test]
    fn today_is_stored_plus_live_time_without_double_counting() {
        let conn = tracker_core::db::open_in_memory().expect("db");
        let code = tracker_core::db::upsert_app(&conn, "code.exe", None, 0).expect("app");
        conn.execute(
            "UPDATE apps SET display_name = 'VS Code' WHERE id = ?1",
            [code.0],
        )
        .expect("name");
        let tz = FixedOffset::east_opt(2 * 3600).expect("offset");
        let day = NaiveDate::from_ymd_opt(2026, 12, 9).expect("date");
        let d = stats::day_range(&tz, day, 4).expect("day");
        let t = d.from_ms + 3_600_000;
        let insert = |start: i64, end: i64, state: &str| {
            conn.execute(
                "INSERT INTO segments (start_ms, end_ms, state, app_id) VALUES (?1, ?2, ?3, ?4)",
                rusqlite::params![start, end, state, code.0],
            )
            .expect("segment");
        };
        // Yesterday (not today), 1 h active, 10 min away, then a stored
        // segment reaching past the settled point (clipped).
        insert(d.from_ms - 600_000, d.from_ms, "active");
        insert(t - 3_600_000, t - 600_000, "active");
        insert(t - 600_000, t, "away");
        insert(t, t + 120_000, "active");
        let settled = t + 60_000;
        let snap = LiveSnapshot {
            settled_ms: settled,
            now_ms: settled + 90_000,
            pieces: vec![
                LivePiece {
                    start_ms: settled,
                    end_ms: settled + 60_000,
                    key: key(State::Active, Some(code), false),
                    pending: false,
                },
                LivePiece {
                    start_ms: settled + 60_000,
                    end_ms: settled + 90_000,
                    key: key(State::Active, Some(code), false),
                    pending: true,
                },
            ],
            current: Some(CurrentFocus {
                key: key(State::Active, Some(code), false),
                since_ms: settled,
            }),
            pending_since_ms: Some(settled + 60_000),
        };
        // 50 min + 1 min stored, 1 min live, 30 s pending.
        assert_eq!(
            tooltip_in(&conn, &tz, Some(&snap), 0).expect("tooltip"),
            "Today: 52 min used · now: VS Code"
        );
        // No tracker: stored time up to now, no "now".
        assert_eq!(
            tooltip_in(&conn, &tz, None, t + 120_000).expect("tooltip"),
            "Today: 52 min used"
        );
    }

    #[test]
    fn private_time_names_no_app() {
        let conn = tracker_core::db::open_in_memory().expect("db");
        let code = tracker_core::db::upsert_app(&conn, "code.exe", None, 0).expect("app");
        let tz = FixedOffset::east_opt(0).expect("offset");
        let d = stats::day_range(&tz, NaiveDate::from_ymd_opt(2026, 12, 9).expect("d"), 4)
            .expect("day");
        let t = d.from_ms + 60_000;
        let k = key(State::Active, Some(code), true);
        let snap = LiveSnapshot {
            settled_ms: t,
            now_ms: t + 5000,
            pieces: vec![LivePiece {
                start_ms: t,
                end_ms: t + 5000,
                key: k,
                pending: false,
            }],
            current: Some(CurrentFocus {
                key: k,
                since_ms: t,
            }),
            pending_since_ms: None,
        };
        let text = tooltip_in(&conn, &tz, Some(&snap), 0).expect("tooltip");
        assert_eq!(text, "Today: 5 s used · now: Private time");
    }
}
