//! Writes, one file per table (SPEC §5).
//!
//! Each upsert returns the row id for a string, inserting it on first sight.
//! Lookups go first so the steady state (string already known) does not write.
//! Statements are prepared through the connection's statement cache.

mod activities;
mod apps;
mod counts;
mod genres;
mod names;
mod privacy;
mod segments;

pub use activities::{ActivityKey, activity_id};
pub use apps::{
    AppInfo, idle_rules, idle_rules_of, is_game, list_apps, refresh_auto_kinds, set_app_idle,
    set_app_kind, set_display_name_if_missing, upsert_app,
};
pub use counts::{
    Listed, add_listed, hides_past, listed, may_count, remove_listed, set_hides_past,
    set_working_list, site_domain, working_list,
};
pub use genres::set_url_genre;
pub use names::{upsert_site, upsert_title, upsert_url};
pub use privacy::{
    Found, NewRule, PastChange, RuleInput, add_rule, alias_id, aliases, change_past, checked_rule,
    covered_ms, delete_alias, delete_rule, mark_hidden, privacy_rules, recompute_hidden,
    rename_alias, search_history, stored_activities, test_rules, update_rule,
};
pub use segments::{
    OVERLAPPING_SQL, cut_after, cut_range, insert_segment, move_segments_back, replace_segments,
    stored_end_ms, update_segment_end, write_segments,
};

#[cfg(test)]
fn count(conn: &rusqlite::Connection, table: &str) -> i64 {
    conn.query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r.get(0))
        .expect("count")
}
