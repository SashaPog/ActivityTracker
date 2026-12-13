//! Tests of what all statistics share.

mod large_history;

use super::*;

/// Task R.0.6: range queries read only rows newer than the range's
/// start, not the whole history.
#[test]
fn range_queries_use_the_end_index() {
    let conn = tracker_store::open_in_memory().expect("db");
    let clipped = format!("WITH {CLIPPED_MAIN} SELECT sum(dur) FROM clipped");
    for sql in [
        clipped.as_str(),
        strip::STRIP_SQL,
        summary::BACKGROUND_SQL,
        tracker_store::repo::OVERLAPPING_SQL,
    ] {
        let plan: Vec<String> = conn
            .prepare(&format!("EXPLAIN QUERY PLAN {sql}"))
            .expect("prepare")
            .query_map(
                rusqlite::params_from_iter((0..sql_params(sql)).map(|_| 0)),
                |r| r.get(3),
            )
            .expect("query")
            .collect::<rusqlite::Result<_>>()
            .expect("plan");
        assert!(
            plan.iter()
                .any(|s| s.contains("seg_layer_end (layer=? AND end_ms>?")),
            "{sql}: {plan:?}"
        );
    }
}

fn sql_params(sql: &str) -> usize {
    (1..=3).filter(|n| sql.contains(&format!("?{n}"))).count()
}
