//! The disk fills up while tracking (task T.1.3): SQLite refuses to grow, the
//! collector keeps what it could not write and goes on once there is room.

use tracker_base::live::Trouble;

use super::*;

fn pragma(h: &Harness, sql: &str) -> i64 {
    let conn = h.collector.store();
    conn.query_row(sql, [], |r| r.get(0)).expect("pragma")
}

/// The database may not grow past what it holds now.
fn fill_disk(h: &Harness) {
    let pages = pragma(h, "PRAGMA page_count");
    pragma(h, &format!("PRAGMA max_page_count = {pages}"));
}

fn free_disk(h: &Harness) {
    pragma(h, "PRAGMA max_page_count = 1000000");
}

/// `n` seconds, each with a new long title, so that the database has to grow.
fn busy_ticks(h: &mut Harness, from: usize, n: usize) -> usize {
    (from..from + n)
        .filter(|i| {
            let title = format!("{i:0>400}");
            h.try_tick(Some(&window("code.exe", &title)), true).is_err()
        })
        .count()
}

#[test]
fn a_full_disk_breaks_no_rows_and_tracking_goes_on_after_it() {
    let mut h = Harness::new();
    assert_eq!(busy_ticks(&mut h, 0, 30), 0);
    h.collector.flush().expect("flush");
    let before = stored_rows(h.collector.store());

    fill_disk(&h);
    let failed = busy_ticks(&mut h, 30, 120);
    assert!(failed > 0, "the disk is not full");
    let trouble = |h: &Harness| h.collector.live_snapshot().trouble;
    assert_eq!(trouble(&h), Some(Trouble::WriteFailed));

    free_disk(&h);
    assert_eq!(busy_ticks(&mut h, 150, 30), 0);
    assert_eq!(trouble(&h), None, "gone once a write worked");
    let rows = h.rows();
    // What was stored before stays; only its open end may have moved on.
    let kept = before.len() - 1;
    assert_eq!(rows[..kept], before[..kept]);
    // The time without room is a hole ("No data"): nothing is made up for it.
    assert!(
        rows.iter().all(|r| r.1 <= 36_000 || r.0 >= 150_000),
        "{rows:?}"
    );
    assert_eq!(rows.last().map(|r| r.1), Some(180_000));
    assert!(
        rows.windows(2).all(|p| p[0].1 <= p[1].0),
        "overlap: {rows:?}"
    );
    assert!(
        rows.iter().all(|r| r.1 >= r.0 && r.2 == "active"),
        "{rows:?}"
    );
    let ok: String = h
        .collector
        .store()
        .query_row("PRAGMA integrity_check", [], |r| r.get(0))
        .expect("check");
    assert_eq!(ok, "ok");
}
