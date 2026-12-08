//! SQLite storage (SPEC §5): connection setup, migrations and writes.

pub mod queries;
pub mod repo;
pub mod schema;
pub mod settings;

pub use queries::{StateTotal, TitleTotal, time_by_state, time_by_title};
pub use repo::{
    cut_range, insert_segment, replace_segments, update_segment_end, upsert_app, upsert_site,
    upsert_title, upsert_url, write_segments,
};
pub use schema::{SCHEMA_VERSION, migrate, open, open_in_memory, open_read_only};
