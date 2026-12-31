//! Browser extension link (SPEC §7): registers the native host on start and
//! runs the pipe server that the host connects to.

use jiff::tz::TimeZone;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use tauri::{AppHandle, Manager, State};
use tracker_base::flavour::Flavour;
use tracker_base::modules::ModuleId;
use tracker_base::pause::Pause;
use tracker_browser::hub::{BrowserEvent, BrowserHub};
use tracker_browser::hub::{BrowserLink, browser_links};
use tracker_browser::protocol::{SiteStatus, TrackingStatus};
use tracker_browser::registration::{self, HOST_EXE};
use tracker_stats::{self as stats, TodayStatus};

use crate::commands::{CmdResult, CommandError, blocking};

/// Browser link state shared with commands.
pub struct Browser {
    pub hub: Arc<BrowserHub>,
    pub data_dir: PathBuf,
    pub host_src: PathBuf,
    /// The last registration's outcome (error text has app paths only).
    pub registered: Mutex<Result<(), String>>,
    /// The pipe server, which ends its threads when this is dropped: the
    /// Browser module's switch stops it. `None` when it is off or did not
    /// start.
    #[cfg(windows)]
    server: Mutex<Option<tracker_browser::pipe_server::PipeServer>>,
}

/// Today's used time and the site in front with its time (popup, task 4.7).
fn today(app: &AppHandle, popup_url: Option<&str>) -> Option<TodayStatus> {
    let tracker = app.try_state::<crate::Tracker>()?;
    let snap = tracker.snapshot();
    let now_ms = jiff::Timestamp::now().as_millisecond();
    let conn = tracker.live_reader().ok()?;
    match stats::today_status(&conn, &TimeZone::system(), now_ms, snap.as_ref(), popup_url) {
        Ok(t) => Some(t),
        Err(e) => {
            tracing::warn!(error = %e, "extension status: today failed");
            None
        }
    }
}

/// Settings → Tracking: whether the popup shows seconds (task 4.7.2).
fn popup_seconds(app: &AppHandle) -> bool {
    let read = |tracker: &crate::Tracker| {
        let conn = tracker.live_reader().ok()?;
        let setting = &tracker_store::settings::POPUP_SHOW_SECONDS;
        setting.read(&conn).ok()
    };
    app.try_state::<crate::Tracker>()
        .and_then(|t| read(&t))
        .unwrap_or(true)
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
    let private_mode = crate::quick::private_mode(app);
    TrackingStatus {
        tracking: pause.is_none(),
        paused_until: match pause {
            Some(Pause::Until(t)) => Some(t),
            _ => None,
        },
        private_mode,
        today_used_ms,
        // Paused or in private mode no site is recorded, so none is shown.
        site: site.filter(|_| pause.is_none() && !private_mode),
        app_version: Some(app.package_info().version.to_string()),
        show_seconds: popup_seconds(app),
        theme: crate::webview::theme_setting(app),
        video_off: !module_effective(app, ModuleId::Video),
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

/// Whether the module is in effect (before the tracker exists: everything is).
fn module_effective(app: &AppHandle, id: ModuleId) -> bool {
    app.try_state::<crate::Tracker>()
        .is_none_or(|t| t.modules.get().contains(id))
}

fn module_on(app: &AppHandle) -> bool {
    module_effective(app, ModuleId::Browser)
}

/// Takes the registration away (the Browser module is off). Logged.
pub fn unregister(flavour: Flavour, data_dir: &Path) -> Result<(), String> {
    #[cfg(windows)]
    {
        match registration::unregister(flavour, data_dir) {
            Ok(()) => {
                tracing::info!("native host unregistered");
                Ok(())
            }
            Err(e) => {
                tracing::warn!(error = %e, "native host not unregistered");
                Err(e.to_string())
            }
        }
    }
    #[cfg(not(windows))]
    {
        let _ = (flavour, data_dir);
        Ok(())
    }
}

/// The Browser module's switch. On: registers and starts the pipe. Off:
/// tells the extensions first, then closes the pipe, joins its threads and
/// removes the registration.
pub fn switch(app: &AppHandle, on: bool) {
    let Some(browser) = app.try_state::<Browser>() else {
        return;
    };
    let flavour = *app.state::<Flavour>();
    let result = if on {
        let result = register(flavour, &browser.data_dir, &browser.host_src);
        #[cfg(windows)]
        start_into(app, flavour, &browser);
        result
    } else {
        #[cfg(windows)]
        stop_server(&browser);
        unregister(flavour, &browser.data_dir)
    };
    if let Ok(mut last) = browser.registered.lock() {
        *last = result;
    }
}

#[cfg(windows)]
fn start_into(app: &AppHandle, flavour: Flavour, browser: &Browser) {
    let Ok(mut slot) = browser.server.lock() else {
        return;
    };
    if slot.is_none() {
        *slot = start_server(app, flavour, &browser.hub);
    }
}

#[cfg(windows)]
fn stop_server(browser: &Browser) {
    // Written before the pipe closes; the host relays it to the extension.
    browser.hub.broadcast_bye();
    std::thread::sleep(std::time::Duration::from_millis(150));
    let server = browser.server.lock().ok().and_then(|mut slot| slot.take());
    // Dropping stops and joins the threads.
    drop(server);
}

/// Registers the host and starts the pipe server. Without a pipe the app
/// runs on; browser segments then have no site data.
pub fn init(app: &AppHandle, flavour: Flavour, data_dir: &Path) {
    let host_src = app
        .path()
        .resource_dir()
        .map_or_else(|_| PathBuf::from(HOST_EXE), |d| d.join(HOST_EXE));
    let on = module_on(app);
    // Off: no registry key, no manifest, no pipe, no thread.
    let registered = if on {
        register(flavour, data_dir, &host_src)
    } else {
        unregister(flavour, data_dir)
    };

    let status_app = app.clone();
    let quick_app = app.clone();
    let hub = BrowserHub::new(move |url| status(&status_app, url))
        .opening(move |host| crate::quick::open_rule(&quick_app, host));
    let hub = Arc::new(hub);
    #[cfg(windows)]
    let server = if on {
        start_server(app, flavour, &hub)
    } else {
        None
    };
    app.manage(Browser {
        hub,
        data_dir: data_dir.to_path_buf(),
        host_src,
        registered: Mutex::new(registered),
        #[cfg(windows)]
        server: Mutex::new(server),
    });
}

#[cfg(windows)]
fn start_server(
    app: &AppHandle,
    flavour: Flavour,
    hub: &Arc<BrowserHub>,
) -> Option<tracker_browser::pipe_server::PipeServer> {
    use tracker_base::model::SystemClock;
    use tracker_browser::pipe_server::PipeServer;
    use tracker_win::pipe::current_user_sid;

    let sid = match current_user_sid() {
        Ok(sid) => sid,
        Err(e) => {
            tracing::error!(error = %e, "no user SID; browser pipe not started");
            return None;
        }
    };
    let Some(tabs) = app.try_state::<crate::Tracker>().map(|t| t.tabs.clone()) else {
        tracing::error!("no tracker; browser pipe not started");
        return None;
    };
    let started = PipeServer::start(
        &flavour.pipe_name(&sid),
        &sid,
        Arc::clone(hub),
        Arc::new(SystemClock::new()),
        Arc::new(move |ev: BrowserEvent| tabs.on_event(&ev)),
    );
    started
        .inspect_err(|e| tracing::error!(error = %e, "browser pipe thread not started"))
        .ok()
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

fn link(app: &AppHandle) -> CmdResult<State<'_, Browser>> {
    app.try_state::<Browser>()
        .ok_or_else(|| CommandError::Internal("browser link not started".into()))
}

/// Writes the host manifest and registry keys again (Settings →
/// "Re-register native host", task 4.7).
#[tauri::command]
pub async fn browser_reregister(app: AppHandle) -> CmdResult<()> {
    blocking(app, |app| {
        let browser = link(app)?;
        crate::modules::require(app, ModuleId::Browser)?;
        let flavour = *app.state::<Flavour>();
        let result = register(flavour, &browser.data_dir, &browser.host_src);
        if let Ok(mut last) = browser.registered.lock() {
            *last = result.clone();
        }
        result.map_err(CommandError::Internal)
    })
    .await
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
}

#[tauri::command]
pub async fn browser_status(app: AppHandle) -> CmdResult<BrowserStatusDto> {
    blocking(app, link_status).await
}

/// Reads the registry of every browser.
fn link_status(app: &AppHandle) -> CmdResult<BrowserStatusDto> {
    let browser = link(app)?;
    let flavour = *app.state::<Flavour>();
    let now_ms = jiff::Timestamp::now().as_millisecond();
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
    let extension_dir = extension_dir(app)
        .filter(|d| d.join("manifest.json").exists())
        .map(|d| plain_path(&d.display().to_string()));
    Ok(BrowserStatusDto {
        extension_id: flavour.extension_id(),
        app_version: app.package_info().version.to_string(),
        browsers,
        register_error,
        extension_dir,
    })
}

/// The folder to load in the browser: installed with the app.
#[cfg(not(debug_assertions))]
fn extension_dir(app: &AppHandle) -> Option<PathBuf> {
    let dir = app.path().resource_dir().ok()?;
    Some(dir.join("browser-extension"))
}

/// The folder to load in the browser: `pnpm tauri dev` makes it in the
/// repository.
#[cfg(debug_assertions)]
fn extension_dir(_app: &AppHandle) -> Option<PathBuf> {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(2)?;
    Some(repo.join("browser-extension-dev"))
}

/// A path as people write it: without the `\\?\` that Windows puts before
/// it, which a browser's folder window does not take.
fn plain_path(path: &str) -> String {
    match path.strip_prefix(r"\\?\UNC\") {
        Some(share) => format!(r"\\{share}"),
        None => path.strip_prefix(r"\\?\").unwrap_or(path).to_owned(),
    }
}

#[cfg(test)]
mod path_tests {
    use super::plain_path;

    #[test]
    fn a_shown_path_has_no_long_path_prefix() {
        assert_eq!(plain_path(r"\\?\C:\App\ext"), r"C:\App\ext");
        assert_eq!(plain_path(r"\\?\UNC\pc\share"), r"\\pc\share");
        assert_eq!(plain_path(r"C:\App\ext"), r"C:\App\ext");
    }
}
