//! Tauri app: starts the tracker runtime and serves read-only queries to the UI.
#![forbid(unsafe_code)]

mod autostart;
mod boot;
mod browser;
mod categories;
#[cfg(test)]
mod command_table;
mod commands;
mod handler;
mod live;
mod lock;
mod modules;
mod old_folder;
mod overlay;
mod quick;
mod report_notice;
mod restart;
mod settings;
#[cfg(windows)]
mod sources;
mod startup;
mod tracker;
mod tracking;
mod tray;
#[cfg(test)]
mod ts_types;
mod webview;
mod widget;

use tauri::{Manager, RunEvent, WindowEvent};
use tracker_base::flavour::Flavour;

use tracker::Tracker;
use tray::MAIN_WINDOW;

/// Shown when a debug build has the prod identifier (SPEC §0).
const REFUSED_START: &str = "This debug build has the prod identifier, so it would write to the \
data you use daily. Start development builds with `pnpm tauri dev`, which uses \
tauri.dev.conf.json (the dev flavour).";

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let context = tauri::generate_context!();
    let flavour = Flavour::from_identifier(&context.config().identifier);
    if !flavour.may_start(cfg!(debug_assertions)) {
        eprintln!("{REFUSED_START}");
        startup::error_box(REFUSED_START);
        std::process::exit(1);
    }
    restart::wait_for_the_old(&context.config().identifier);
    let mut builder = tauri::Builder::default()
        // First, so a second launch only focuses this one (SPEC §1). An
        // autostart launch while running opens nothing.
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            if !autostart::starts_minimized(&args) {
                tray::open_dashboard(app);
            }
        }));
    // Prod only (SPEC §10): dev never registers autostart.
    if flavour.allows_autostart() {
        builder = builder.plugin(
            tauri_plugin_autostart::Builder::new()
                .args([autostart::MINIMIZED_ARG])
                .build(),
        );
    }
    let app = builder
        .plugin(overlay::shortcut_plugin())
        .plugin(tauri_plugin_notification::init())
        // The tracker owns this process's keyboard/mouse Raw Input
        // registration (SPEC §2.2.1); tao must not register its own.
        .device_event_filter(tauri::DeviceEventFilter::Always)
        .setup(move |app| boot::start(app, flavour))
        .invoke_handler(handler::commands())
        .on_window_event(|window, event| {
            // A new window starts locked (SPEC §6.5).
            if window.label() == MAIN_WINDOW
                && matches!(event, WindowEvent::Destroyed)
                && let Some(lock) = window.try_state::<lock::Lock>()
            {
                lock.close();
            }
        })
        .build(context)
        .expect("error while building tauri application");

    app.run(|handle, event| match event {
        // Closing the last window destroys it but keeps the app in the
        // tray; only Quit (`exit` with a code) ends it (SPEC §9.1).
        RunEvent::ExitRequested {
            code: None, api, ..
        } => {
            api.prevent_exit();
            tracing::info!("dashboard closed; running in the tray");
        }
        RunEvent::Exit => {
            // So that the open segment is written before the exit.
            if let Some(tracker) = handle.try_state::<Tracker>() {
                tracker.stop();
            }
        }
        _ => {}
    });
}
