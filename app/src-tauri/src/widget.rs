//! The tray widget (SPEC §9.8, task 7.8): a small window near the tray with
//! today at a glance. It has two commands of its own, is opened from the tray
//! menu, and is destroyed when it loses the focus.

use jiff::Timestamp;
use jiff::tz::TimeZone;
use rusqlite::Connection;
use serde::Serialize;
use tauri::{AppHandle, Manager, PhysicalPosition, WebviewUrl, WebviewWindowBuilder, WindowEvent};
use tracker_base::live::LiveSnapshot;
use tracker_stats::{NowLabel, TodayParts, stats_blocks, stats_summary};

use crate::Tracker;
use crate::commands::{CmdResult, blocking};

pub const LABEL: &str = "widget";
const WIDTH: f64 = 320.0;
const HEIGHT: f64 = 220.0;
/// Distance from the corner of the work area.
const MARGIN: f64 = 12.0;

/// Today, live time included. Names only, never titles.
#[derive(Debug, Clone, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "WidgetToday"))]
pub struct Today {
    #[cfg_attr(test, ts(type = "number"))]
    pub used_ms: i64,
    /// Active, passive, AFK.
    #[cfg_attr(test, ts(type = "number[]"))]
    pub state_ms: [i64; 3],
    /// Browser, Apps, Games.
    #[cfg_attr(test, ts(type = "number[]"))]
    pub block_ms: [i64; 3],
    /// What is in front: a name, "Private time", "Desktop" or "Away".
    pub now: Option<String>,
}

fn label(now: NowLabel) -> String {
    match now {
        NowLabel::App(name) | NowLabel::Alias(name) => name,
        NowLabel::Private => "Private time".to_owned(),
        NowLabel::Desktop => "Desktop".to_owned(),
        NowLabel::Away(_) => "Away".to_owned(),
    }
}

fn today(
    conn: &Connection,
    tz: &TimeZone,
    now_ms: i64,
    snap: Option<&LiveSnapshot>,
) -> CmdResult<Today> {
    let today = TodayParts::at(conn, tz, now_ms, snap)?;
    let totals = today.totals(&stats_summary(conn, today.stored)?);
    let blocks = today.blocks(&stats_blocks(conn, today.stored)?);
    Ok(Today {
        used_ms: totals.used_ms(),
        // Pending time counts as active until it is settled.
        state_ms: [
            totals.active_ms + totals.pending_ms,
            totals.passive_ms,
            totals.afk_ms,
        ],
        block_ms: [blocks.browser_ms, blocks.apps_ms, blocks.games_ms],
        now: today.live.and_then(|l| l.now).map(|n| label(n.label)),
    })
}

#[tauri::command]
pub async fn widget_today(app: AppHandle) -> CmdResult<Today> {
    blocking(app, |app| {
        let tracker = app.state::<Tracker>();
        let snap = tracker.snapshot();
        // Nothing is revealed here: hidden names stay covered.
        let conn = tracker.live_reader()?;
        let now = Timestamp::now().as_millisecond();
        today(&conn, &TimeZone::system(), now, snap.as_ref())
    })
    .await
}

/// Closes the widget; `dashboard`: and opens the dashboard.
#[tauri::command]
pub async fn widget_close(app: AppHandle, dashboard: bool) -> CmdResult<()> {
    if dashboard {
        crate::tray::open_dashboard(&app);
    }
    close(&app);
    Ok(())
}

fn close(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(LABEL)
        && let Err(e) = window.destroy()
    {
        tracing::warn!(error = %e, "widget not closed");
    }
}

/// Bottom right of the primary monitor's work area, where the tray is.
fn corner(app: &AppHandle) -> Option<PhysicalPosition<i32>> {
    let monitor = app.primary_monitor().ok().flatten()?;
    let area = monitor.work_area();
    let scale = monitor.scale_factor();
    let inset = |size: f64| ((size + MARGIN) * scale).round() as i32;
    let right = area.position.x + i32::try_from(area.size.width).ok()?;
    let bottom = area.position.y + i32::try_from(area.size.height).ok()?;
    Some(PhysicalPosition::new(
        right - inset(WIDTH),
        bottom - inset(HEIGHT),
    ))
}

fn create(app: &AppHandle) -> tauri::Result<()> {
    let window = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("widget.html".into()))
        .title("Activity Tracker widget")
        .inner_size(WIDTH, HEIGHT)
        .decorations(false)
        .resizable(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .visible(false)
        .build()?;
    if let Some(at) = corner(app) {
        window.set_position(at)?;
    }
    window.show()?;
    window.set_focus()?;
    let app = app.clone();
    window.on_window_event(move |event| {
        if matches!(event, WindowEvent::Focused(false)) {
            close(&app);
        }
    });
    Ok(())
}

/// Opens the widget, or brings it forward.
pub fn open(app: &AppHandle) {
    let result = match app.get_webview_window(LABEL) {
        Some(window) => window.set_focus(),
        None => create(app),
    };
    if let Err(e) = result {
        tracing::warn!(error = %e, "widget not opened");
    }
}
