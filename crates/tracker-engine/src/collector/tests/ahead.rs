//! Stored time that lies ahead of the clock (tasks F.1.10, F.1.5): after a
//! restart nothing is written over it, the collector says so, and the user
//! can have it removed.

use tracker_base::live::Trouble;

use super::*;
use crate::collector::record_again;

/// A collector started over one desktop row, `from_s..to_s` after T0.
fn started_over(from_s: i64, to_s: i64) -> Harness {
    let conn = open_in_memory().expect("db");
    conn.execute(
        "INSERT INTO segments (start_ms, end_ms, layer, state) VALUES (?1, ?2, 'main', 'active')",
        [T0 + from_s * 1000, T0 + to_s * 1000],
    )
    .expect("row");
    Harness::with_store(conn)
}

fn trouble(h: &Harness) -> Option<Trouble> {
    h.collector.live_snapshot().trouble
}

fn editor() -> WindowInfo {
    window("code.exe", "main.rs")
}

#[test]
fn a_restart_behind_stored_time_writes_nothing_over_it() {
    let mut h = started_over(-60, 600);
    h.ticks(20, Some(&editor()), true);
    assert_eq!(h.rows().len(), 1, "only the row it started over");
    let until_ms = T0 + 600_000;
    assert_eq!(trouble(&h), Some(Trouble::ClockBehind { until_ms }));

    // Once the clock has passed it, recording goes on by itself.
    h.skip(600_000);
    h.ticks(20, Some(&editor()), true);
    assert_eq!(trouble(&h), None);
    assert!(h.rows().len() > 1);
}

#[test]
fn record_again_removes_what_lies_ahead_and_records_at_once() {
    let mut h = started_over(-60, 600);
    h.ticks(5, Some(&editor()), true);
    let now_ms = h.clock.now_ms();
    record_again(&mut h.collector, now_ms).expect("record again");
    assert_eq!(trouble(&h), None);
    h.ticks(5, Some(&editor()), true);
    let rows: Vec<_> = h.rows().into_iter().map(|r| (r.0, r.1)).collect();
    // The old row up to now, then the new time.
    assert_eq!(rows, [(-60_000, 5000), (5000, 10_000)]);
}

#[test]
fn record_again_without_that_trouble_removes_nothing() {
    let mut h = started_over(-60, -10);
    h.ticks(5, Some(&editor()), true);
    let before = h.rows();
    record_again(&mut h.collector, T0 - 30_000).expect("nothing to do");
    assert_eq!(h.rows(), before);
}

#[test]
fn a_clock_a_few_seconds_behind_is_not_worth_a_word() {
    let mut h = started_over(-60, 4);
    h.ticks(2, Some(&editor()), true);
    assert_eq!(trouble(&h), None);
}
