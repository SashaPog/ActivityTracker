//! Tray icon, menu and dashboard window lifecycle (SPEC §9.1, §9.8).
//!
//! Closing the dashboard destroys its WebView; the app keeps running in the
//! tray and the window is recreated from the config on "Open dashboard".
//! The tooltip ("Today: 5 h 12 min used · now: …") is refreshed when the
//! pointer enters the icon, from the privacy-filtered live snapshot. While
//! tracking is paused the icon is grey with a pause badge, the tooltip says
//! so and Resume is enabled (task 3.7).

use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use chrono::{Local, TimeZone};
use rusqlite::Connection;
use tauri::image::Image;
use tauri::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, WebviewWindowBuilder, Wry};
use tracker_core::collector::LiveSnapshot;
use tracker_core::flavour::Flavour;
use tracker_core::pause::Pause;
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

/// What the tray changes when the pause does.
struct TrayState {
    resume: MenuItem<Wry>,
    icon: Option<Image<'static>>,
    paused_icon: Option<Image<'static>>,
}

/// Creates the tray icon with its menu. Resume is enabled while paused.
pub fn create(app: &AppHandle) -> tauri::Result<TrayIcon> {
    let open = MenuItem::with_id(app, id::OPEN, "Open dashboard", true, None::<&str>)?;
    let pause = Submenu::with_id_and_items(
        app,
        "pause",
        "Pause",
        true,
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

    let dev = flavour(app) == Flavour::Dev;
    let icon = app.default_window_icon().map(|i| {
        if dev {
            Image::new_owned(dev_icon(i.rgba()), i.width(), i.height())
        } else {
            i.clone().to_owned()
        }
    });
    let paused_icon = icon.as_ref().map(|i| {
        Image::new_owned(
            paused_icon(i.rgba(), i.width(), i.height()),
            i.width(),
            i.height(),
        )
    });
    let mut builder = TrayIconBuilder::with_id(TRAY_ID)
        .tooltip(with_label(flavour(app), APP_NAME))
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(on_menu_event)
        .on_tray_icon_event(on_tray_event);
    if let Some(icon) = &icon {
        builder = builder.icon(icon.clone());
    }
    let tray = builder.build(app)?;
    app.manage(TrayState {
        resume,
        icon,
        paused_icon,
    });
    Ok(tray)
}

/// Shows `pause` in the tray: icon, Resume item and tooltip.
pub fn show_pause(app: &AppHandle, pause: Option<Pause>) {
    let Some(state) = app.try_state::<TrayState>() else {
        return;
    };
    let _ = state.resume.set_enabled(pause.is_some());
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        let icon = if pause.is_some() {
            &state.paused_icon
        } else {
            &state.icon
        };
        if let Err(e) = tray.set_icon(icon.clone()) {
            tracing::warn!(error = %e, "tray icon not set");
        }
    }
    refresh_tooltip(app);
}

fn pause_for(app: &AppHandle, minutes: Option<u32>) {
    if let Err(e) = crate::tracking::pause(app, minutes) {
        tracing::error!(error = %e, "pause failed");
    }
}

fn on_menu_event(app: &AppHandle, event: MenuEvent) {
    match event.id().as_ref() {
        id::OPEN => open_dashboard(app),
        id::PAUSE_15 => pause_for(app, Some(15)),
        id::PAUSE_30 => pause_for(app, Some(30)),
        id::PAUSE_60 => pause_for(app, Some(60)),
        id::PAUSE_UNTIL_RESUMED => pause_for(app, None),
        id::RESUME => crate::tracking::resume(app),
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
            let text = with_label(flavour(&app), &tooltip_now(&app));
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

/// The running flavour (managed at startup; prod if missing).
fn flavour(app: &AppHandle) -> Flavour {
    app.try_state::<Flavour>().map_or(Flavour::Prod, |f| *f)
}

/// `text` with the flavour's marker in front: "DEV · Today: …".
pub fn with_label(flavour: Flavour, text: &str) -> String {
    match flavour.label() {
        Some(label) => format!("{label} · {text}"),
        None => text.to_owned(),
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
    let pause = crate::tracking::current(app);
    let result = match tracker.reader.lock() {
        Ok(conn) => tooltip_in(&conn, &Local, snap.as_ref(), now_ms, pause),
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

/// The tooltip for "today" (at `now_ms`) in `tz`: stored used time up to
/// the snapshot's settled point plus the live (incl. pending) used time
/// after it. Without a snapshot (tracker not running) only stored time
/// counts. While paused it names the pause instead of what is in front.
pub fn tooltip_in<Tz: TimeZone>(
    conn: &Connection,
    tz: &Tz,
    snap: Option<&LiveSnapshot>,
    now_ms: i64,
    pause: Option<Pause>,
) -> Result<String, CommandError> {
    let hour = tracker_core::db::settings::day_start_hour(conn)?;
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
    if let Some(p) = pause {
        return Ok(paused_text(used, p, now_ms));
    }
    Ok(tooltip_text(used, now.as_ref()))
}

/// "Today: 5 h 12 min used · paused, 12 min left" (or "until resumed").
pub fn paused_text(used_ms: i64, pause: Pause, now_ms: i64) -> String {
    let rest = match pause {
        // Rounded up: "1 min left" until the very end.
        Pause::Until(t) => {
            let left_ms = t.saturating_sub(now_ms).max(0);
            let minutes = (left_ms + 59_999) / 60_000;
            format!("paused, {} left", format_duration(minutes * 60_000))
        }
        Pause::UntilResumed => "paused until resumed".to_owned(),
    };
    format!("Today: {} used · {rest}", format_duration(used_ms))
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

/// The paused tray icon: `rgba` (`width` × `height`) greyed and dimmed,
/// with a white pause sign on a dark badge in the lower right corner.
pub fn paused_icon(rgba: &[u8], width: u32, height: u32) -> Vec<u8> {
    let (w, h) = (width as usize, height as usize);
    let mut out = rgba.to_vec();
    for px in out.as_chunks_mut::<4>().0 {
        let lum = (u32::from(px[0]) * 30 + u32::from(px[1]) * 59 + u32::from(px[2]) * 11) / 100;
        // Dimmed to 60 %; fits in u8 since lum <= 255.
        let grey = u8::try_from(lum * 3 / 5).unwrap_or(u8::MAX);
        px[0] = grey;
        px[1] = grey;
        px[2] = grey;
    }
    // Badge: the lower right 55 % square; bars inside it.
    let side = w.min(h) * 55 / 100;
    let (bx, by) = (w - side, h - side);
    let bar_w = (side * 22 / 100).max(1);
    let gap = (side * 16 / 100).max(1);
    let bar_h = side * 60 / 100;
    let bars_x = bx + (side - 2 * bar_w - gap) / 2;
    let bars_y = by + (side - bar_h) / 2;
    for y in by..h {
        for x in bx..w {
            let in_bar = (bars_y..bars_y + bar_h).contains(&y)
                && ((bars_x..bars_x + bar_w).contains(&x)
                    || (bars_x + bar_w + gap..bars_x + 2 * bar_w + gap).contains(&x));
            let color = if in_bar {
                [255, 255, 255]
            } else {
                [24, 27, 34]
            };
            let i = (y * w + x) * 4;
            if let Some(px) = out.get_mut(i..i + 4) {
                px.copy_from_slice(&[color[0], color[1], color[2], 255]);
            }
        }
    }
    out
}

/// The dev tray icon: `rgba` recoloured orange by brightness (alpha kept),
/// so a dev build is told apart from prod at a glance.
pub fn dev_icon(rgba: &[u8]) -> Vec<u8> {
    const DARK: [u32; 3] = [70, 38, 6];
    const LIGHT: [u32; 3] = [255, 176, 48];
    let mut out = rgba.to_vec();
    for px in out.as_chunks_mut::<4>().0 {
        let lum = (u32::from(px[0]) * 30 + u32::from(px[1]) * 59 + u32::from(px[2]) * 11) / 100;
        for c in 0..3 {
            let v = (DARK[c] * (255 - lum) + LIGHT[c] * lum) / 255;
            px[c] = u8::try_from(v).unwrap_or(u8::MAX);
        }
    }
    out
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
            site_id: None,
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
            session: None,
            bg_watch: Vec::new(),
            bg_audio: Vec::new(),
        };
        // 50 min + 1 min stored, 1 min live, 30 s pending.
        assert_eq!(
            tooltip_in(&conn, &tz, Some(&snap), snap.now_ms, None).expect("tooltip"),
            "Today: 52 min used · now: VS Code"
        );
        // No tracker: stored time up to now, no "now".
        assert_eq!(
            tooltip_in(&conn, &tz, None, t + 120_000, None).expect("tooltip"),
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
            session: None,
            bg_watch: Vec::new(),
            bg_audio: Vec::new(),
        };
        let text = tooltip_in(&conn, &tz, Some(&snap), t + 5000, None).expect("tooltip");
        assert_eq!(text, "Today: 5 s used · now: Private time");
    }

    #[test]
    fn paused_tooltip_names_the_pause() {
        let used = (5 * 60 + 12) * 60_000;
        assert_eq!(
            paused_text(used, Pause::Until(1_000_000), 1_000_000 - 12 * 60_000),
            "Today: 5 h 12 min used · paused, 12 min left"
        );
        assert_eq!(
            paused_text(used, Pause::Until(1_000_000), 1_000_000 - 1000),
            "Today: 5 h 12 min used · paused, 1 min left"
        );
        assert_eq!(
            paused_text(used, Pause::UntilResumed, 0),
            "Today: 5 h 12 min used · paused until resumed"
        );
    }

    #[test]
    fn paused_tooltip_uses_stored_time_without_now() {
        let conn = tracker_core::db::open_in_memory().expect("db");
        let tz = FixedOffset::east_opt(0).expect("offset");
        let d = stats::day_range(&tz, NaiveDate::from_ymd_opt(2026, 12, 9).expect("d"), 4)
            .expect("day");
        let text = tooltip_in(
            &conn,
            &tz,
            None,
            d.from_ms + 1000,
            Some(Pause::UntilResumed),
        )
        .expect("tooltip");
        assert_eq!(text, "Today: 0 s used · paused until resumed");
    }

    #[test]
    fn paused_icon_is_grey_with_a_white_pause_sign() {
        let (w, h) = (32u32, 32u32);
        let rgba: Vec<u8> = [91u8, 140, 255, 255].repeat((w * h) as usize);
        let out = paused_icon(&rgba, w, h);
        assert_eq!(out.len(), rgba.len());
        let px = |x: usize, y: usize| &out[(y * 32 + x) * 4..(y * 32 + x) * 4 + 4];
        let top_left = px(2, 2);
        assert!(
            top_left[0] == top_left[1] && top_left[1] == top_left[2],
            "grey"
        );
        assert!(top_left[0] < 140, "dimmed");
        // Badge: x, y in 15..32; bars 3 px wide at x 19..22 and 24..27,
        // y 18..28.
        assert_eq!(px(20, 24), &[255, 255, 255, 255], "left bar");
        assert_eq!(px(25, 24), &[255, 255, 255, 255], "right bar");
        assert_eq!(px(23, 24), &[24, 27, 34, 255], "gap between bars");
        assert_eq!(px(20, 16), &[24, 27, 34, 255], "above the bars");
        assert_eq!(px(16, 16), &[24, 27, 34, 255], "badge corner");
    }

    #[test]
    fn dev_builds_are_marked() {
        assert_eq!(
            with_label(Flavour::Prod, "Today: 1 min used"),
            "Today: 1 min used"
        );
        assert_eq!(
            with_label(Flavour::Dev, "Today: 1 min used"),
            "DEV · Today: 1 min used"
        );
        let blue = [91u8, 140, 255, 200];
        let out = dev_icon(&blue);
        assert!(out[0] > out[2], "orange, not blue: {out:?}");
        assert_eq!(out[3], 200, "alpha kept");
    }
}
