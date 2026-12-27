//! Every command with the types of its arguments and result (AUDIT T3, C2).
//! `ts_types.rs` writes the table into `generated.ts` as the type `Commands`,
//! which the UI's `call` is typed by, so a command or argument that the UI
//! names wrongly does not compile.
//!
//! Three things keep this table equal to the commands themselves:
//! - each line names the function, and the compiler compares its types;
//! - the names of the arguments, which Tauri takes from the function and
//!   cannot be read at compile time, are compared with the source in a test;
//! - `handler.rs` already tests that every command is in `command_names.rs`,
//!   and a test below that this table has the same names.

use std::future::Future;

use tauri::AppHandle;
use ts_rs::{Config, TS};

use crate::commands::{CmdResult, CommandError};

/// One command as the UI sees it: the name, the arguments as `(name, type)`
/// with the TypeScript names of the argument (camel case, as Tauri expects
/// them) and the type of the result.
pub struct Entry {
    pub name: &'static str,
    pub rust_args: &'static [&'static str],
    pub args: Vec<(String, String)>,
    pub result: String,
}

// The functions below are never called: they only make the compiler compare
// the types of a command with its line in the table.
fn async0<R, F: Future<Output = CmdResult<R>>>(_: fn(AppHandle) -> F) {}
fn async1<A, R, F: Future<Output = CmdResult<R>>>(_: fn(AppHandle, A) -> F) {}
fn async2<A, B, R, F: Future<Output = CmdResult<R>>>(_: fn(AppHandle, A, B) -> F) {}
fn async3<A, B, C, R, F: Future<Output = CmdResult<R>>>(_: fn(AppHandle, A, B, C) -> F) {}
fn sync0<R>(_: fn(AppHandle) -> R) {}
fn sync1<A, R>(_: fn(AppHandle, A) -> R) {}

macro_rules! check {
    (async $path:path, $r:ty) => {
        async0::<$r, _>($path)
    };
    (async $path:path, $r:ty, $a:ty) => {
        async1::<$a, $r, _>($path)
    };
    (async $path:path, $r:ty, $a:ty, $b:ty) => {
        async2::<$a, $b, $r, _>($path)
    };
    (async $path:path, $r:ty, $a:ty, $b:ty, $c:ty) => {
        async3::<$a, $b, $c, $r, _>($path)
    };
    (sync $path:path, $r:ty) => {
        sync0::<$r>($path)
    };
    (sync $path:path, $r:ty, $a:ty) => {
        sync1::<$a, $r>($path)
    };
    // A plain function that can fail.
    (fallible $path:path, $r:ty, $a:ty) => {
        sync1::<$a, Result<$r, CommandError>>($path)
    };
}

/// The TypeScript name of `T`: what `ts-rs` says, with the unit as `void`.
fn ts<T: TS>(cfg: &Config) -> String {
    match T::name(cfg).as_str() {
        "null" => "void".into(),
        name => name.into(),
    }
}

fn camel(snake: &str) -> String {
    let mut out = String::new();
    for (i, part) in snake.split('_').enumerate() {
        let mut chars = part.chars();
        match (i, chars.next()) {
            (0, Some(c)) => out.push(c),
            (_, Some(c)) => out.extend(c.to_uppercase()),
            _ => {}
        }
        out.push_str(chars.as_str());
    }
    out
}

/// The TypeScript type of `ty`, or the one given by hand after `=>` for what
/// `ts-rs` cannot name (the settings are a JSON map).
macro_rules! ts_of {
    ($cfg:expr, $ty:ty) => {
        ts::<$ty>($cfg)
    };
    ($cfg:expr, $ty:ty => $by_hand:literal) => {
        String::from($by_hand)
    };
}

macro_rules! table {
    ($($kind:ident $name:ident($($arg:ident: $ty:ty $(=> $ats:literal)?),*) -> $ret:ty $(=> $rts:literal)? = $path:path;)*) => {
        /// Compile-time comparison with the real functions.
        #[allow(dead_code)]
        fn signatures() {
            $(check!($kind $path, $ret $(, $ty)*);)*
        }

        pub fn entries(cfg: &Config) -> Vec<Entry> {
            vec![$(Entry {
                name: stringify!($name),
                rust_args: &[$(stringify!($arg)),*],
                args: vec![$((
                    camel(stringify!($arg)),
                    ts_of!(cfg, $ty $(=> $ats)?),
                )),*],
                result: ts_of!(cfg, $ret $(=> $rts)?),
            }),*]
        }
    };
}

use crate::commands::counts::{ListArg, ListedArg, PartArg};
use crate::commands::stats::{DetailQuery, TopQuery};
use crate::commands::{AppKindArg, RangeArg, SignalsArg};
use crate::{
    autostart, browser, commands, live, modules, overlay, settings as app_settings, tracking,
    widget,
};

table! {
    async stats_summary(range: RangeArg, until_ms: Option<i64>) -> commands::SummaryDto = commands::stats::stats_summary;
    async stats_background(range: RangeArg, until_ms: Option<i64>) -> commands::BackgroundDto = commands::stats::stats_background;
    async stats_blocks(range: RangeArg, until_ms: Option<i64>) -> commands::BlocksDto = commands::stats::stats_blocks;
    async stats_top(query: TopQuery) -> commands::TopDto = commands::stats::stats_top;
    async stats_block_detail(query: DetailQuery) -> commands::DetailDto = commands::stats::stats_block_detail;
    async stats_strips(range: RangeArg, until_ms: Option<i64>) -> commands::StripsDto = commands::stats::stats_strips;
    async stats_rail(range: RangeArg, until_ms: Option<i64>) -> commands::RailDto = commands::stats::stats_rail;
    async stats_days(range: RangeArg, until_ms: Option<i64>) -> commands::DaysDto = commands::stats::stats_days;
    async stats_current_day() -> String = commands::stats::stats_current_day;
    sync live_set_detail(on: bool) -> () = live::live_set_detail;
    async live_now() -> Option<live::LiveDto> = live::live_now;
    async record_again() -> () = live::record_again;
    async categories_get() -> commands::categories::CategoriesDto = commands::categories::categories_get;
    async categories_change(change: commands::categories::ChangeArg) -> () = commands::categories::categories_change;
    async categories_preview(change: commands::categories::ChangeArg) -> commands::categories::PreviewDto = commands::categories::categories_preview;
    async categories_undo() -> bool = commands::categories::categories_undo;
    async categories_levels(names: Vec<String>) -> () = commands::categories::categories_levels;
    async categories_alias(alias: i64, category: Option<i64>) -> () = commands::categories::categories_alias;
    async categories_overview(range: RangeArg) -> commands::categories::OverviewDto = commands::categories::categories_overview;
    async categories_search(text: String) -> Vec<commands::categories::EntryDto> = commands::categories::categories_search;
    async categories_uncategorized() -> Vec<commands::categories::EntryDto> = commands::categories::categories_uncategorized;
    async categories_test(text: String) -> commands::categories::RuleTestDto = commands::categories::categories_test;
    async stats_timeline(range: RangeArg) -> commands::timeline::TimelineDto = commands::timeline::stats_timeline;
    async stats_focus(range: RangeArg) -> commands::habits::FocusDto = commands::habits::stats_focus;
    async stats_switches(range: RangeArg) -> commands::habits::SwitchesDto = commands::habits::stats_switches;
    async stats_heatmap(range: RangeArg) -> commands::habits::HeatmapDto = commands::habits::stats_heatmap;
    async stats_game_sessions(range: RangeArg) -> commands::habits::SessionsDto = commands::habits::stats_game_sessions;
    async stats_played(range: RangeArg) -> commands::habits::PlayedDto = commands::habits::stats_played;
    async report_get(week: Option<String>, detailed: bool) -> tracker_reports::Report = commands::reports::report_get;
    async widget_today() -> widget::Today = widget::widget_today;
    async widget_close(dashboard: bool) -> () = widget::widget_close;
    async modules_get() -> Vec<modules::ModuleDto> = modules::modules_get;
    async modules_set(key: String, on: bool) -> Vec<modules::ModuleDto> = modules::modules_set;
    async settings_get() -> serde_json::Map<String, serde_json::Value> => "Settings" = app_settings::settings_get;
    async settings_set(changes: serde_json::Map<String, serde_json::Value> => "Partial<Settings>") -> () = app_settings::settings_set;
    async app_set_kind(id: i64, kind: Option<AppKindArg>) -> () = commands::apps::app_set_kind;
    async app_update(id: i64, threshold_s: Option<u32>, signals: Option<SignalsArg>) -> () = commands::apps::app_update;
    async apps_list() -> Vec<commands::AppDto> = commands::apps::apps_list;
    async counts_get(part: PartArg) -> commands::counts::CountsDto = commands::counts::counts_get;
    async counts_turn(part: PartArg, list: Option<ListArg>) -> () = commands::counts::counts_turn;
    async counts_hide_past(list: ListArg, on: bool) -> () = commands::counts::counts_hide_past;
    async counts_change(change_of: ListedArg) -> () = commands::counts::counts_change;
    async counts_add(part: PartArg, list: ListArg, name: String) -> () = commands::counts::counts_add;
    async data_info() -> commands::data::DataInfoDto = commands::data::data_info;
    async privacy_take_request() -> Option<commands::privacy::RuleRequestDto> = commands::privacy::privacy_take_request;
    async privacy_get() -> commands::privacy::PrivacyDto = commands::privacy::privacy_get;
    async privacy_add(rule: commands::privacy::RuleArg, apply_past: bool) -> u32 = commands::privacy::privacy_add;
    async privacy_update(id: i64, rule: commands::privacy::RuleArg) -> () = commands::privacy::privacy_update;
    async privacy_delete(id: i64, restore: bool) -> u32 = commands::privacy::privacy_delete;
    async privacy_test(text: String) -> Vec<commands::privacy::RuleDto> = commands::privacy::privacy_test;
    async privacy_search(text: String) -> Vec<commands::privacy::FoundDto> = commands::privacy::privacy_search;
    async privacy_covers(match_type: tracker_base::privacy::MatchType, pattern: String) -> f64 = commands::privacy::privacy_covers;
    async alias_rename(id: i64, name: String) -> () = commands::privacy::alias_rename;
    async alias_delete(id: i64) -> () = commands::privacy::alias_delete;
    async private_mode_get() -> bool = commands::privacy::private_mode_get;
    async private_mode_set(on: bool) -> () = commands::privacy::private_mode_set;
    async pin_status() -> commands::pin::PinStatusDto = commands::pin::pin_status;
    async pin_unlock(pin: String) -> commands::pin::PinStatusDto = commands::pin::pin_unlock;
    async pin_lock() -> () = commands::pin::pin_lock;
    async pin_touch() -> () = commands::pin::pin_touch;
    async pin_set(pin: String) -> commands::pin::PinStatusDto = commands::pin::pin_set;
    async pin_remove() -> commands::pin::PinStatusDto = commands::pin::pin_remove;
    async pin_set_detailed(on: bool) -> commands::pin::PinStatusDto = commands::pin::pin_set_detailed;
    async pin_reset() -> commands::pin::PinStatusDto = commands::pin::pin_reset;
    sync tracking_status() -> tracking::TrackingStatusDto = tracking::tracking_status;
    fallible tracking_pause(minutes: Option<u32>) -> () = tracking::tracking_pause;
    sync tracking_resume() -> () = tracking::tracking_resume;
    async autostart_get() -> autostart::AutostartDto = autostart::autostart_get;
    async autostart_set(on: bool) -> () = autostart::autostart_set;
    async browser_reregister() -> () = browser::browser_reregister;
    async browser_status() -> browser::BrowserStatusDto = browser::browser_status;
    sync overlay_get() -> overlay::OverlayStatusDto = overlay::change::overlay_get;
    async overlay_set(settings: tracker_overlay::OverlaySettings) -> overlay::OverlayStatusDto = overlay::change::overlay_set;
    sync overlay_move_start() -> overlay::OverlayStatusDto = overlay::change::overlay_move_start;
    async overlay_move_end(save: bool) -> () = overlay::change::overlay_move_end;
    sync overlay_ready() -> () = overlay::change::overlay_ready;
}

/// The arguments of `name` as the function in the source declares them
/// (without the app handle).
fn source_args(name: &str) -> Vec<String> {
    let found = sources().into_iter().find_map(|text| {
        let (_, after) = text.split_once(&format!("fn {name}("))?;
        let mut depth = 1;
        let end = after.find(|c| {
            match c {
                '(' | '<' | '[' => depth += 1,
                ')' | '>' | ']' => depth -= 1,
                _ => {}
            }
            depth == 0
        })?;
        Some(after[..end].to_owned())
    });
    let list = found.unwrap_or_else(|| panic!("no function {name}"));
    split_top_level(&list)
        .iter()
        .skip(1)
        .filter_map(|p| p.split_once(':').map(|(n, _)| n.trim().to_owned()))
        .collect()
}

/// Splits a parameter list at the commas outside `<>`, `()` and `[]`.
fn split_top_level(list: &str) -> Vec<String> {
    let (mut parts, mut depth, mut start) = (Vec::new(), 0, 0);
    for (i, c) in list.char_indices() {
        match c {
            '(' | '<' | '[' => depth += 1,
            ')' | '>' | ']' => depth -= 1,
            ',' if depth == 0 => {
                parts.push(list[start..i].to_owned());
                start = i + 1;
            }
            _ => {}
        }
    }
    parts.push(list[start..].to_owned());
    parts.retain(|p| !p.trim().is_empty());
    parts
}

fn sources() -> Vec<String> {
    fn walk(dir: &std::path::Path, out: &mut Vec<String>) {
        for entry in std::fs::read_dir(dir).expect("dir").flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(&path, out);
            } else if path.extension().is_some_and(|e| e == "rs")
                && !path.ends_with("command_table.rs")
            {
                out.push(std::fs::read_to_string(&path).expect("source"));
            }
        }
    }
    let mut out = Vec::new();
    walk(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut out,
    );
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_arguments_have_the_names_of_the_functions() {
        let cfg = Config::new();
        for e in entries(&cfg) {
            assert_eq!(source_args(e.name), e.rust_args, "{}", e.name);
        }
    }

    #[test]
    fn names_are_camel_case_as_tauri_wants_them() {
        assert_eq!(camel("until_ms"), "untilMs");
        assert_eq!(camel("threshold_s"), "thresholdS");
        assert_eq!(camel("id"), "id");
    }
}
