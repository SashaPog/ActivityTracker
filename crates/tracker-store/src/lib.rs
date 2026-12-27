//! SQLite storage (SPEC §5): connection setup, migrations, settings and
//! writes. Reads for the UI live in `tracker-stats`.
#![forbid(unsafe_code)]

/// The database file name in the data dir (SPEC §5).
pub const DB_FILE: &str = "tracker.db";

pub mod backup;
pub mod cover;
mod error;
pub mod pin;
pub mod repo;
pub mod salt;
pub mod schema;
mod segment_store;
pub mod settings;

pub use error::{Result, StoreError};
pub use repo::{
    AppInfo, Listed, add_listed, cut_range, hides_past, insert_segment, list_apps, listed,
    may_count, refresh_auto_kinds, remove_listed, replace_segments, set_app_idle, set_app_kind,
    set_display_name_if_missing, set_hides_past, set_working_list, site_domain, update_segment_end,
    upsert_app, upsert_site, upsert_title, upsert_url, working_list, write_segments,
};
pub use schema::{SCHEMA_VERSION, migrate, open, open_in_memory, open_read_only};
pub use segment_store::SegmentStore;
