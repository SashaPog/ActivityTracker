//! How the dashboard looks (SPEC §9.1, §9.2).

use std::collections::BTreeMap;

use super::CORE;
use super::table::{Setting, Writer, any};

/// Which design the dashboard has (SPEC §9.1).
pub static UI_LAYOUT: Setting<String> = Setting {
    key: "ui.layout",
    module: CORE,
    writer: Writer::Ui,
    default: || "classic".to_owned(),
    check: layout,
};

fn layout(name: String) -> std::result::Result<String, &'static str> {
    match name.as_str() {
        "ledger" | "classic" => Ok(name),
        _ => Err("must be ledger or classic"),
    }
}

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
    check: motion,
};

fn motion(name: String) -> std::result::Result<String, &'static str> {
    match name.as_str() {
        "on" | "off" | "system" => Ok(name),
        _ => Err("must be on, off or system"),
    }
}

/// The calm mode: the numbers stay, the extras go (SPEC §9.1).
pub static UI_CALM: Setting<bool> = Setting {
    key: "ui.calm",
    module: CORE,
    writer: Writer::Ui,
    default: || false,
    check: any,
};
