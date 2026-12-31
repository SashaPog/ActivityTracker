//! How the dashboard looks (SPEC §9.1, §9.2).

use std::collections::BTreeMap;

use super::CORE;
use super::table::{Setting, Writer, any, one_of};

/// Which design the dashboard has (SPEC §9.1).
pub static UI_LAYOUT: Setting<String> = Setting {
    key: "ui.layout",
    module: CORE,
    writer: Writer::Ui,
    default: || "classic".to_owned(),
    check: |v| one_of(v, &["ledger", "classic"], "must be ledger or classic"),
};

/// The blocks that are always shown at one detail level (SPEC §9.2), over
/// the dashboard's switch.
pub static UI_BLOCK_LEVELS: Setting<BTreeMap<String, String>> = Setting {
    key: "ui.block_levels",
    module: CORE,
    writer: Writer::Ui,
    default: BTreeMap::new,
    check: block_levels,
};

fn block_levels(
    levels: BTreeMap<String, String>,
) -> std::result::Result<BTreeMap<String, String>, &'static str> {
    let block = |b: &str| matches!(b, "browser" | "apps" | "games");
    let level = |l: &str| matches!(l, "compact" | "detailed");
    if levels.iter().all(|(b, l)| block(b) && level(l)) {
        Ok(levels)
    } else {
        Err("must map a block to a detail level")
    }
}

/// Whether the main window moves: `system` follows Windows (SPEC §9.1).
pub static UI_MOTION: Setting<String> = Setting {
    key: "ui.motion",
    module: CORE,
    writer: Writer::Ui,
    default: || "on".to_owned(),
    check: |v| one_of(v, &["on", "off", "system"], "must be on, off or system"),
};

/// Dark, light, or `system`: as Windows sets the mode for apps (SPEC §9.1).
pub static UI_THEME: Setting<String> = Setting {
    key: "ui.theme",
    module: CORE,
    writer: Writer::Ui,
    default: || "dark".to_owned(),
    check: |v| {
        one_of(
            v,
            &["dark", "light", "system"],
            "must be dark, light or system",
        )
    },
};

/// How a time of day is written: `system` as Windows does (SPEC §9.1).
pub static UI_TIME_FORMAT: Setting<String> = Setting {
    key: "ui.time_format",
    module: CORE,
    writer: Writer::Ui,
    default: || "24h".to_owned(),
    check: |v| one_of(v, &["24h", "12h", "system"], "must be 24h, 12h or system"),
};

/// The range the dashboard opens on, always the current one (SPEC §9.1).
pub static UI_OPEN_KIND: Setting<String> = Setting {
    key: "ui.open_kind",
    module: CORE,
    writer: Writer::Ui,
    default: || "day".to_owned(),
    check: |v| one_of(v, &["day", "week", "month"], "must be day, week or month"),
};

/// The calm mode: the numbers stay, the extras go (SPEC §9.1).
pub static UI_CALM: Setting<bool> = Setting {
    key: "ui.calm",
    module: CORE,
    writer: Writer::Ui,
    default: || false,
    check: any,
};
