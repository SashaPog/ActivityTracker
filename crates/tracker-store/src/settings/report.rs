//! The weekly report (SPEC §9.4).

use super::table::{Setting, Writer, any};

const REPORTS: &str = "reports";

/// Whether "Weekly report ready" is said.
pub static REPORT_NOTIFY: Setting<bool> = Setting {
    key: "report.notify",
    module: REPORTS,
    writer: Writer::Ui,
    default: || true,
    check: any,
};

/// The Monday of the week it was last said for; empty: never.
pub static REPORT_ANNOUNCED_WEEK: Setting<String> = Setting {
    key: "report.announced_week",
    module: REPORTS,
    writer: Writer::App,
    default: String::new,
    check: any,
};
