//! The commands the windows can call. Which window may call which is decided by
//! the files in `capabilities/`; a command must also be in
//! `command_names.rs`, from which the build makes its permission. The tests
//! here compare the three.

use tauri::Wry;
use tauri::ipc::Invoke;

use crate::{autostart, browser, commands, live, modules, overlay, settings, tracking, widget};

/// The categories commands and the statistics have lists of their own, the
/// others the last.
pub fn commands() -> impl Fn(Invoke<Wry>) -> bool + Send + Sync + 'static {
    let categories = categories();
    let stats = stats();
    let core = core();
    move |invoke| {
        let name = invoke.message.command();
        if name.starts_with("categories_") {
            categories(invoke)
        } else if name.starts_with("stats_") || name.starts_with("report_") {
            stats(invoke)
        } else {
            core(invoke)
        }
    }
}

fn categories() -> impl Fn(Invoke<Wry>) -> bool + Send + Sync + 'static {
    tauri::generate_handler![
        commands::categories::categories_get,
        commands::categories::categories_change,
        commands::categories::categories_preview,
        commands::categories::categories_undo,
        commands::categories::categories_levels,
        commands::categories::categories_alias,
        commands::categories::categories_overview,
        commands::categories::categories_search,
        commands::categories::categories_uncategorized,
        commands::categories::categories_test,
    ]
}

fn stats() -> impl Fn(Invoke<Wry>) -> bool + Send + Sync + 'static {
    tauri::generate_handler![
        commands::stats::stats_summary,
        commands::stats::stats_background,
        commands::stats::stats_blocks,
        commands::stats::stats_top,
        commands::stats::stats_block_detail,
        commands::stats::stats_strips,
        commands::stats::stats_rail,
        commands::stats::stats_days,
        commands::stats::stats_current_day,
        commands::timeline::stats_timeline,
        commands::habits::stats_focus,
        commands::habits::stats_switches,
        commands::habits::stats_heatmap,
        commands::habits::stats_game_sessions,
        commands::habits::stats_played,
        commands::reports::report_get,
    ]
}

fn core() -> impl Fn(Invoke<Wry>) -> bool + Send + Sync + 'static {
    tauri::generate_handler![
        live::live_set_detail,
        live::live_now,
        live::record_again,
        widget::widget_today,
        widget::widget_close,
        modules::modules_get,
        modules::modules_set,
        settings::settings_get,
        settings::settings_set,
        commands::apps::app_set_kind,
        commands::apps::app_update,
        commands::apps::apps_list,
        commands::counts::counts_get,
        commands::counts::counts_turn,
        commands::counts::counts_hide_past,
        commands::counts::counts_change,
        commands::counts::counts_add,
        commands::data::data_info,
        commands::privacy::privacy_get,
        commands::privacy::privacy_take_request,
        commands::privacy::privacy_add,
        commands::privacy::privacy_update,
        commands::privacy::privacy_delete,
        commands::privacy::privacy_test,
        commands::privacy::privacy_search,
        commands::privacy::privacy_covers,
        commands::privacy::alias_rename,
        commands::privacy::alias_delete,
        commands::privacy::private_mode_get,
        commands::privacy::private_mode_set,
        commands::pin::pin_status,
        commands::pin::pin_unlock,
        commands::pin::pin_lock,
        commands::pin::pin_touch,
        commands::pin::pin_set,
        commands::pin::pin_remove,
        commands::pin::pin_set_detailed,
        commands::pin::pin_reset,
        tracking::tracking_status,
        tracking::tracking_pause,
        tracking::tracking_resume,
        autostart::autostart_get,
        autostart::autostart_set,
        browser::browser_reregister,
        browser::browser_status,
        overlay::change::overlay_get,
        overlay::change::overlay_set,
        overlay::change::overlay_move_start,
        overlay::change::overlay_move_end,
        overlay::change::overlay_ready,
    ]
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use serde_json::json;
    use tauri::WebviewWindowBuilder;
    use tauri::ipc::{CallbackFn, InvokeBody};
    use tauri::test::{INVOKE_KEY, MockRuntime, get_ipc_response, mock_builder};
    use tauri::webview::InvokeRequest;

    #[path = "../../../command_names.rs"]
    mod command_names;
    use command_names::COMMANDS;

    /// The names in the `generate_handler!` lists above.
    fn registered() -> BTreeSet<&'static str> {
        let source = include_str!("handler.rs");
        let (code, _) = source.split_once("#[cfg(test)]").expect("tests");
        let lists = code.split("generate_handler![").skip(1);
        let paths = lists
            .flat_map(|l| l.split_once(']').expect("end of the list").0.split(','))
            .map(str::trim)
            .filter(|p| !p.is_empty());
        paths.map(|p| p.rsplit("::").next().unwrap_or(p)).collect()
    }

    /// The app with its real capabilities. Commands that get through do
    /// nothing.
    fn app() -> tauri::App<MockRuntime> {
        mock_builder()
            .invoke_handler(|invoke| {
                invoke.resolver.resolve(());
                true
            })
            .build(tauri::generate_context!())
            .expect("app")
    }

    /// The commands the window `label` can call.
    fn allowed(app: &tauri::App<MockRuntime>, label: &str) -> BTreeSet<&'static str> {
        let window = WebviewWindowBuilder::new(app, label, tauri::WebviewUrl::default())
            .build()
            .expect("window");
        let call = |cmd: &str| {
            get_ipc_response(
                &window,
                InvokeRequest {
                    cmd: cmd.into(),
                    callback: CallbackFn(0),
                    error: CallbackFn(1),
                    url: "http://tauri.localhost".parse().expect("url"),
                    body: InvokeBody::Json(json!({})),
                    headers: tauri::http::HeaderMap::default(),
                    invoke_key: INVOKE_KEY.to_owned(),
                },
            )
        };
        let names = COMMANDS.iter().copied();
        names.filter(|cmd| call(cmd).is_ok()).collect()
    }

    #[test]
    fn the_command_table_of_the_ui_types_has_every_command() {
        let cfg = ts_rs::Config::new();
        let table: BTreeSet<_> = crate::command_table::entries(&cfg)
            .iter()
            .map(|e| e.name)
            .collect();
        assert_eq!(table, COMMANDS.iter().copied().collect());
    }

    #[test]
    fn every_command_has_a_permission() {
        assert_eq!(registered(), COMMANDS.iter().copied().collect());
    }

    #[test]
    fn a_window_can_call_only_its_commands() {
        let app = app();
        let end_move = "overlay_move_end";
        let mut dashboard: BTreeSet<_> = COMMANDS.iter().copied().collect();
        // Only an overlay window has these to say.
        let ready = "overlay_ready";
        dashboard.remove(end_move);
        dashboard.remove(ready);
        let widgets = BTreeSet::from(["widget_close", "widget_today"]);
        dashboard.retain(|c| !widgets.contains(c));
        assert_eq!(allowed(&app, "widget"), widgets);
        assert_eq!(allowed(&app, "main"), dashboard);
        for label in ["overlay", "overlay-pill"] {
            let overlays = BTreeSet::from([end_move, ready]);
            assert_eq!(allowed(&app, label), overlays, "{label}");
        }
        assert_eq!(allowed(&app, "other"), BTreeSet::new());
    }
}
