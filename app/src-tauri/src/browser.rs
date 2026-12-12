//! Browser extension link (SPEC §7): registers the native host on start and
//! runs the pipe server that the host connects to.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tauri::{AppHandle, Manager};
use tracker_core::browser::hub::{BrowserEvent, BrowserHub};
use tracker_core::browser::hub::{BrowserLink, browser_links};
use tracker_core::browser::protocol::{SiteStatus, TrackingStatus};
use tracker_core::browser::registration::{self, HOST_EXE};
use tracker_core::flavour::Flavour;
use tracker_core::pause::Pause;
use tracker_core::stats::{self, TodayStatus};

/// Browser link state shared with commands.
pub struct Browser {
    pub hub: Arc<BrowserHub>,
    pub data_dir: PathBuf,
    pub host_src: PathBuf,
    /// The last registration's outcome (error text has app paths only).
    pub registered: Mutex<Result<(), String>>,
}

/// How long the status waits for the collector's snapshot.
const SNAPSHOT_TIMEOUT: Duration = Duration::from_millis(500);

/// Today's used time and the site in front with its time (popup, task 4.7).
fn today(app: &AppHandle, popup_url: Option<&str>) -> Option<TodayStatus> {
    let tracker = app.try_state::<crate::Tracker>()?;
    let snap = tracker
        .runtime
        .lock()
        .ok()
        .and_then(|rt| rt.as_ref()?.live_snapshot(SNAPSHOT_TIMEOUT));
    let now_ms = chrono::Utc::now().timestamp_millis();
    let conn = tracker.reader.lock().ok()?;
    match stats::today_status(&conn, &chrono::Local, now_ms, snap.as_ref(), popup_url) {
        Ok(t) => Some(t),
        Err(e) => {
            tracing::warn!(error = %e, "extension status: today failed");
            None
        }
    }
}

/// Settings → Tracking: whether the popup shows seconds (task 4.7.2).
fn popup_seconds(app: &AppHandle) -> bool {
    let Some(tracker) = app.try_state::<crate::Tracker>() else {
        return true;
    };
    let Ok(conn) = tracker.reader.lock() else {
        return true;
    };
    tracker_core::db::settings::popup_show_seconds(&conn).unwrap_or(true)
}

/// The tracking status the extension sees (§7.3); `popup_url` is the
/// popup's own tab (task 4.7.1).
fn status(app: &AppHandle, popup_url: Option<&str>) -> TrackingStatus {
    let pause = crate::tracking::current(app);
    let today = today(app, popup_url);
    let (today_used_ms, site) = match today {
        Some(t) => (
            Some(t.used_ms),
            t.site
                .map(|(domain, today_ms)| SiteStatus { domain, today_ms }),
        ),
        None => (None, None),
    };
    TrackingStatus {
        tracking: pause.is_none(),
        paused_until: match pause {
            Some(Pause::Until(t)) => Some(t),
            _ => None,
        },
        private_mode: false,
        today_used_ms,
        // Paused: nothing is recorded, so no site is shown.
        site: if pause.is_none() { site } else { None },
        app_version: Some(app.package_info().version.to_string()),
        show_seconds: popup_seconds(app),
    }
}

/// Writes the host manifest and registry keys. Logged; never fatal.
pub fn register(flavour: Flavour, data_dir: &Path, host_src: &Path) -> Result<(), String> {
    #[cfg(windows)]
    {
        match registration::register(flavour, data_dir, host_src) {
            Ok(_) => {
                tracing::info!("native host registered");
                Ok(())
            }
            Err(e) => {
                tracing::warn!(error = %e, "native host not registered");
                Err(e.to_string())
            }
        }
    }
    #[cfg(not(windows))]
    {
        let _ = (flavour, data_dir, host_src);
        Err("Windows only".into())
    }
}

/// Registers the host and starts the pipe server. Without a pipe the app
/// runs on; browser segments then have no site data.
pub fn init(app: &AppHandle, flavour: Flavour, data_dir: &Path) {
    let host_src = app
        .path()
        .resource_dir()
        .map(|d| d.join(HOST_EXE))
        .unwrap_or_else(|_| PathBuf::from(HOST_EXE));
    let registered = register(flavour, data_dir, &host_src);

    let status_app = app.clone();
    let hub = Arc::new(BrowserHub::new(move |url| status(&status_app, url)));
    #[cfg(windows)]
    start_server(app, flavour, &hub);
    app.manage(Browser {
        hub,
        data_dir: data_dir.to_path_buf(),
        host_src,
        registered: Mutex::new(registered),
    });
}

#[cfg(windows)]
fn start_server(app: &AppHandle, flavour: Flavour, hub: &Arc<BrowserHub>) {
    use tracker_core::model::SystemClock;
    use tracker_core::platform::windows::pipe::current_user_sid;

    let sid = match current_user_sid() {
        Ok(sid) => sid,
        Err(e) => {
            tracing::error!(error = %e, "no user SID; browser pipe not started");
            return;
        }
    };
    // A sink per event, not one held for good: the runtime's shutdown
    // waits until every sink is dropped.
    let events_app = app.clone();
    let on_event = Arc::new(move |ev: BrowserEvent| {
        let sink = events_app
            .try_state::<crate::Tracker>()
            .and_then(|t| t.runtime.lock().ok()?.as_ref()?.event_sink());
        if let Some(sink) = sink {
            sink.send_browser(ev);
        }
    });
    if let Err(e) = tracker_core::browser::pipe_server::spawn(
        flavour.pipe_name(&sid),
        &sid,
        Arc::clone(hub),
        Arc::new(SystemClock::new()),
        on_event,
    ) {
        tracing::error!(error = %e, "browser pipe thread not started");
    }
}

/// Tells connected extensions that the tracking status changed.
///
/// Off the caller's thread: the status reads the DB and waits for the
/// collector's snapshot, and pause / resume may run on the main thread.
pub fn broadcast_status(app: &AppHandle) {
    let Some(browser) = app.try_state::<Browser>() else {
        return;
    };
    if browser.hub.connections().is_empty() {
        return;
    }
    let hub = Arc::clone(&browser.hub);
    if let Err(e) = std::thread::Builder::new()
        .name("browser-status".into())
        .spawn(move || hub.broadcast_status())
    {
        tracing::warn!(error = %e, "extension status not sent");
    }
}

/// Writes the host manifest and registry keys again (Settings →
/// "Re-register native host", task 4.7).
#[tauri::command]
pub fn browser_reregister(app: AppHandle) -> Result<(), crate::commands::CommandError> {
    let browser = app.try_state::<Browser>().ok_or_else(|| {
        crate::commands::CommandError::Internal("browser link not started".into())
    })?;
    let flavour = *app.state::<Flavour>();
    let result = register(flavour, &browser.data_dir, &browser.host_src);
    if let Ok(mut last) = browser.registered.lock() {
        *last = result.clone();
    }
    result.map_err(crate::commands::CommandError::Internal)
}

/// Settings → Tracking → Browser extension (task 4.7).
#[derive(Debug, Clone, serde::Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "BrowserStatus"))]
pub struct BrowserStatusDto {
    /// This flavour's extension ID.
    pub extension_id: &'static str,
    /// The app's version, which the extension's should match (task 5.9).
    pub app_version: String,
    /// Per-browser link state, in a fixed order.
    pub browsers: Vec<BrowserLink>,
    /// The last registration's error, if it failed.
    pub register_error: Option<String>,
    /// The bundled extension folder to load unpacked, if it exists.
    pub extension_dir: Option<String>,
    /// The popup shows durations with seconds (task 4.7.2).
    pub popup_show_seconds: bool,
}

#[tauri::command]
pub fn browser_status(app: AppHandle) -> Result<BrowserStatusDto, crate::commands::CommandError> {
    let browser = app.try_state::<Browser>().ok_or_else(|| {
        crate::commands::CommandError::Internal("browser link not started".into())
    })?;
    let flavour = *app.state::<Flavour>();
    let now_ms = chrono::Utc::now().timestamp_millis();
    let data_dir = browser.data_dir.clone();
    let browsers = browser_links(&browser.hub.connections(), now_ms, |t| {
        #[cfg(windows)]
        {
            registration::is_registered(flavour, &data_dir, t)
        }
        #[cfg(not(windows))]
        {
            let _ = (t, &data_dir);
            false
        }
    });
    let register_error = browser
        .registered
        .lock()
        .ok()
        .and_then(|r| r.as_ref().err().cloned());
    let extension_dir = app
        .path()
        .resource_dir()
        .ok()
        .map(|d| d.join("browser-extension"))
        .filter(|d| d.join("manifest.json").exists())
        .map(|d| d.display().to_string());
    Ok(BrowserStatusDto {
        extension_id: flavour.extension_id(),
        app_version: app.package_info().version.to_string(),
        browsers,
        register_error,
        extension_dir,
        popup_show_seconds: popup_seconds(&app),
    })
}

/// Settings → Tracking → "Show seconds in the popup" (task 4.7.2); open
/// popups get the new status at once.
#[tauri::command]
pub fn browser_set_popup_seconds(
    app: AppHandle,
    on: bool,
) -> Result<(), crate::commands::CommandError> {
    let tracker = app.state::<crate::Tracker>();
    // The reader is read-only; a short-lived writer is fine for a rare edit.
    let conn = tracker_core::db::open(&tracker.db_path)?;
    tracker_core::db::settings::set_popup_show_seconds(&conn, on)?;
    broadcast_status(&app);
    Ok(())
}
