//! The TypeScript types of the commands and events, generated from the Rust
//! ones (AUDIT T3) into `app/src/api/generated.ts`. `pnpm types:update` writes
//! the file; without `UPDATE_TYPES` the test only compares.

use std::any::TypeId;
use std::collections::{BTreeMap, HashSet};
use std::path::Path;

use serde_json::Value;
use ts_rs::{Config, TS, TypeVisitor};

use crate::autostart::AutostartDto;
use crate::browser::BrowserStatusDto;
use tracker_stats::Block;

use crate::commands::categories::{
    CategoriesDto, ChangeArg, EntryDto, OverviewDto, PreviewDto, RuleTestDto,
};
use crate::commands::data::DataInfoDto;
use crate::commands::habits::{FocusDto, HeatmapDto, PlayedDto, SessionsDto, SwitchesDto};
use crate::commands::pin::PinStatusDto;
use crate::commands::privacy::{AliasDto, FoundDto, PrivacyDto, RuleArg, RuleDto, RuleRequestDto};
use crate::commands::stats::{DetailQuery, TopQuery};
use crate::commands::timeline::TimelineDto;
use crate::commands::{
    AppDto, BackgroundDto, BlocksDto, DaysDto, DetailDto, RailDto, RangeArg, StripsDto, SummaryDto,
    TopDto, TopKeyDto,
};
use crate::live::LiveDto;
use crate::modules::ModuleDto;
use crate::overlay::{OverlayDto, OverlayStatusDto};
use crate::tracking::TrackingStatusDto;
use tracker_base::privacy::{Level, MatchType};

const FILE: &str = "../src/api/generated.ts";
const HEADER: &str = "// Generated from the Rust types by `pnpm types:update`. Don't edit.\n";

/// Declarations by name, so that the order in the file never changes.
struct Types {
    cfg: Config,
    seen: HashSet<TypeId>,
    decls: BTreeMap<String, String>,
}

impl TypeVisitor for Types {
    fn visit<T: TS + 'static + ?Sized>(&mut self) {
        if !self.seen.insert(TypeId::of::<T>()) {
            return;
        }
        // Only derived types have a path of their own; `i64` and `Vec` don't.
        if T::output_path().is_some() {
            let docs = T::docs().unwrap_or_default();
            let decl = format!("{docs}export {}\n", T::decl(&self.cfg));
            self.decls.insert(T::ident(&self.cfg), decl);
        }
        T::visit_dependencies(self);
        T::visit_generics(self);
    }
}

macro_rules! visit {
    ($types:ident: $($t:ty),* $(,)?) => { $($types.visit::<$t>();)* };
}

/// What `settings_get` returns and `settings_set` takes a part of: the settings
/// table, with the types of the defaults.
fn settings() -> String {
    let conn = tracker_store::open_in_memory().expect("db");
    let mut decl = String::from(
        "/**\n * The settings the UI reads and writes, by key.\n */\nexport type Settings = {\n",
    );
    for s in crate::settings::for_ui() {
        let ts = match s.read_json(&conn).expect("default") {
            Value::Bool(_) => "boolean",
            Value::Number(_) => "number",
            Value::String(_) => "string",
            // The only list so far holds ids.
            Value::Array(_) => "string[]",
            // The only map so far: a word per name.
            Value::Object(_) => "{ [name: string]: string }",
            other @ Value::Null => panic!("no TypeScript type for {}: {other}", s.key()),
        };
        decl.push_str(&format!("\"{}\": {ts},\n", s.key()));
    }
    decl + "};\n"
}

/// The names of the events Rust sends, as constants for the UI.
fn events() -> String {
    let names = [
        ("LIVE_EVENT", crate::live::LIVE_EVENT),
        ("RULE_REQUEST_EVENT", crate::quick::RULE_REQUEST_EVENT),
        ("TRACKING_EVENT", crate::tracking::TRACKING_EVENT),
        ("OVERLAY_EVENT", crate::overlay::OVERLAY_EVENT),
        (
            "OVERLAY_CHANGED_EVENT",
            crate::overlay::change::CHANGED_EVENT,
        ),
    ];
    let lines = names.map(|(name, value)| format!("export const {name} = \"{value}\";\n"));
    lines.concat()
}

/// The codes of a command error.
fn error_codes() -> String {
    let codes: Vec<String> = crate::commands::ERROR_CODES
        .iter()
        .map(|c| format!("\"{c}\""))
        .collect();
    let list = codes.join(", ");
    format!(
        "export const ERROR_CODES = [{list}] as const;\nexport type ErrorCode = (typeof ERROR_CODES)[number];\n"
    )
}

/// Every command with its arguments and result: what `call` is typed by.
/// An argument that may be left out (`Option` in Rust) is optional.
fn commands() -> String {
    let cfg = Config::new().with_large_int("number");
    let mut decl = String::from("export type Commands = {\n");
    for e in crate::command_table::entries(&cfg) {
        let args: Vec<String> = e
            .args
            .iter()
            .map(|(name, ts)| match ts.strip_suffix(" | null") {
                Some(inner) => format!("{name}?: {inner} | null"),
                None => format!("{name}: {ts}"),
            })
            .collect();
        let args = if args.is_empty() {
            "undefined".to_owned()
        } else {
            format!("{{ {} }}", args.join("; "))
        };
        decl.push_str(&format!(
            "{}: {{ args: {args}; result: {} }};\n",
            e.name, e.result
        ));
    }
    decl + "};\n"
}

fn generate() -> String {
    let mut types = Types {
        // serde_json writes an i64 as a number.
        cfg: Config::new().with_large_int("number"),
        seen: HashSet::new(),
        decls: BTreeMap::new(),
    };
    // What a command takes or returns, or an event carries. The types these
    // hold follow by themselves.
    visit!(types:
        AppDto, AutostartDto, BackgroundDto, Block, BlocksDto,
        BrowserStatusDto, DataInfoDto, DetailDto, LiveDto, ModuleDto, OverlayDto, OverlayStatusDto,
        DetailQuery, RangeArg, StripsDto, SummaryDto, TopDto, TopKeyDto, TopQuery, RailDto, DaysDto,
        TrackingStatusDto, PinStatusDto,
        PrivacyDto, RuleRequestDto, RuleArg, RuleDto, AliasDto, FoundDto, MatchType, Level,
        crate::widget::Today, tracker_reports::Report, FocusDto, HeatmapDto, PlayedDto, SessionsDto, SwitchesDto, TimelineDto, CategoriesDto, ChangeArg, EntryDto, OverviewDto, PreviewDto, RuleTestDto,
        crate::commands::counts::CountsDto, crate::commands::counts::PartArg,
        crate::commands::counts::ListedArg,
    );
    types.decls.insert("Settings".into(), settings());
    types.decls.insert("Commands".into(), commands());
    types.decls.insert("Events".into(), events());
    types.decls.insert("ErrorCode".into(), error_codes());
    let decls: Vec<String> = types.decls.into_values().collect();
    format!("{HEADER}\n{}", decls.join("\n"))
}

/// Compares `generated` with `file`, or writes it with `UPDATE_TYPES`.
pub(crate) fn compare_or_write(file: &str, generated: &str) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(file);
    if std::env::var_os("UPDATE_TYPES").is_some() {
        std::fs::write(&path, generated).expect("write the file");
        return;
    }
    let stored = std::fs::read_to_string(&path)
        .unwrap_or_default()
        .replace("\r\n", "\n");
    assert!(
        stored == generated,
        "{file} is out of date: run `pnpm types:update`"
    );
}

#[test]
fn typescript_types_are_up_to_date() {
    compare_or_write(FILE, &generate());
}
