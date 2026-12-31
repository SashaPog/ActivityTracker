//! What the dashboard shows and how (SPEC §9.2; Settings → Dashboard).

use super::CORE;
use super::table::{Setting, Writer, any, one_of};

/// Every duration on the dashboard shows seconds (task 4.10.1).
pub static DASHBOARD_SHOW_SECONDS: Setting<bool> = Setting {
    key: "dashboard.show_seconds",
    module: CORE,
    writer: Writer::Ui,
    default: || true,
    check: any,
};

/// The top entries (`app:3`, `site:youtube.com`) that Detailed shows as one
/// row, without their titles or pages (task F.1.14). What is recorded does
/// not change.
pub static DASHBOARD_ONE_ROW: Setting<Vec<String>> = Setting {
    key: "dashboard.one_row",
    module: CORE,
    writer: Writer::Ui,
    default: Vec::new,
    check: entry_ids,
};

/// Each id once, in order; a limit so that no page can grow the table.
fn entry_ids(mut ids: Vec<String>) -> std::result::Result<Vec<String>, &'static str> {
    if ids.len() > 500 || ids.iter().any(|id| id.len() > 300) {
        return Err("too many or too long entry ids");
    }
    ids.sort();
    ids.dedup();
    Ok(ids)
}

/// The cards the user hid, by the ids of the UI's manifests. Their time is
/// still recorded.
pub static DASHBOARD_HIDDEN: Setting<Vec<String>> = Setting {
    key: "dashboard.hidden",
    module: CORE,
    writer: Writer::Ui,
    default: Vec::new,
    check: card_ids,
};

/// The parts and cards in the user's order; one that is not named keeps its
/// usual place.
pub static DASHBOARD_ORDER: Setting<Vec<String>> = Setting {
    key: "dashboard.order",
    module: CORE,
    writer: Writer::Ui,
    default: Vec::new,
    check: card_ids,
};

/// Each id once, where it is first. An id this version does not know stays:
/// a card of a module that comes back.
fn card_ids(ids: Vec<String>) -> std::result::Result<Vec<String>, &'static str> {
    if ids.len() > 100 || ids.iter().any(|id| id.len() > 50) {
        return Err("too many or too long card ids");
    }
    let mut once: Vec<String> = Vec::with_capacity(ids.len());
    for id in ids {
        if !once.contains(&id) {
            once.push(id);
        }
    }
    Ok(once)
}

/// What the big number of a block counts.
pub static DASHBOARD_BLOCK_NUMBER: Setting<String> = Setting {
    key: "dashboard.block_number",
    module: CORE,
    writer: Writer::Ui,
    default: || "used".to_owned(),
    check: |v| one_of(v, &["used", "active"], "must be used or active"),
};

/// What the day timeline starts with; `last`: as it was left.
pub static DASHBOARD_STRIP_SPAN: Setting<String> = Setting {
    key: "dashboard.strip_span",
    module: CORE,
    writer: Writer::Ui,
    default: || "last".to_owned(),
    check: |v| one_of(v, &["last", "day", "active"], "must be last, day or active"),
};

pub static DASHBOARD_STRIP_HEIGHT: Setting<String> = Setting {
    key: "dashboard.strip_height",
    module: CORE,
    writer: Writer::Ui,
    default: || "normal".to_owned(),
    check: |v| one_of(v, &["normal", "tall"], "must be normal or tall"),
};

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(list: &[&str]) -> Vec<String> {
        list.iter().map(|&id| id.to_owned()).collect()
    }

    #[test]
    fn card_ids_keep_their_order_and_stand_once() {
        let stored = card_ids(ids(&["games", "apps", "games", "browser"]));
        assert_eq!(stored, Ok(ids(&["games", "apps", "browser"])));
        assert!(card_ids(vec!["x".to_owned(); 101]).is_err());
        assert!(card_ids(vec!["x".repeat(51)]).is_err());
    }
}
