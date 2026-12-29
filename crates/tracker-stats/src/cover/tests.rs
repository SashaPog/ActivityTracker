use jiff::tz::TimeZone;
use tracker_base::live::{CurrentFocus, LivePiece};
use tracker_base::model::{Layer, Segment, State};
use tracker_base::privacy::{Level, MatchType};
use tracker_store::repo::{NewRule, add_rule, alias_id, upsert_site};
use tracker_store::{cover::reveal, insert_segment, open_in_memory, upsert_app, upsert_title};

use super::*;
use crate::{NowLabel, TimeRange, live_overlay, stats_top, today_status};

const T: i64 = 1_765_000_000_000;

/// A minute of a diary app, and a minute of a site, stored; the diary is in
/// front now.
fn hidden_history(cover_name: Option<&str>) -> (Connection, LiveSnapshot) {
    let mut conn = open_in_memory().expect("db");
    let diary = upsert_app(&conn, "diary.exe", None, 0).expect("app");
    let chrome = upsert_app(&conn, "chrome.exe", None, 0).expect("app");
    let title = upsert_title(&conn, "Dear diary").expect("title");
    let site = upsert_site(&conn, "reddit.com").expect("site");
    let key = |app, site, title| SampleKey {
        layer: Layer::Main,
        state: State::Active,
        app_id: Some(app),
        title_id: title,
        url_id: None,
        site_id: site,
        alias_id: None,
        kept_id: None,
        addr_hash: None,
        private: false,
        away_reason: None,
    };
    let diary = key(diary, None, Some(title));
    let reddit = key(chrome, Some(site), None);
    for (start, k) in [(0, diary), (60_000, reddit)] {
        let seg = Segment::new(T + start, T + start + 60_000, k).expect("segment");
        insert_segment(&conn, &seg).expect("insert");
    }
    let alias = cover_name.map(|n| alias_id(&conn, n).expect("alias"));
    for (match_type, pattern) in [
        (MatchType::App, "diary.exe"),
        (MatchType::Domain, "reddit.com"),
    ] {
        let rule = NewRule {
            match_type,
            pattern: pattern.into(),
            level: Level::Hidden,
            alias,
            record_duration: false,
            keep_name: None,
        };
        add_rule(&mut conn, &rule, 0).expect("rule");
    }
    let snap = LiveSnapshot {
        trouble: None,
        settled_ms: T + 120_000,
        now_ms: T + 125_000,
        pieces: vec![LivePiece {
            start_ms: T + 120_000,
            end_ms: T + 125_000,
            key: diary,
            pending: false,
        }],
        current: Some(CurrentFocus {
            key: diary,
            since_ms: T + 120_000,
        }),
        session: None,
        bg_watch: Vec::new(),
        bg_audio: Vec::new(),
        playing: Vec::new(),
        pending_since_ms: None,
    };
    (conn, snap)
}

/// Everything the top list, the live part and the popup would show.
fn shown(conn: &Connection, snap: &LiveSnapshot) -> String {
    let range = TimeRange {
        from_ms: T,
        to_ms: T + 130_000,
    };
    let top = stats_top(conn, range, crate::counted::Block::Apps, 10).expect("top");
    let browser = stats_top(conn, range, crate::counted::Block::Browser, 10).expect("top");
    let live = live_overlay(conn, &TimeZone::UTC, 4, snap).expect("live");
    let popup = today_status(conn, &TimeZone::UTC, snap.now_ms, Some(snap), None).expect("popup");
    format!("{top:?} {browser:?} {live:?} {popup:?}")
}

#[test]
fn hidden_names_show_as_their_cover_unless_revealed() {
    for (cover_name, label) in [
        (Some("Journal"), NowLabel::Alias("Journal".into())),
        (None, NowLabel::Private),
    ] {
        let (conn, snap) = hidden_history(cover_name);
        let covered = shown(&conn, &snap);
        for secret in ["diary", "Dear", "reddit"] {
            assert!(!covered.contains(secret), "{secret} in {covered}");
        }
        let live = live_overlay(&conn, &TimeZone::UTC, 4, &snap).expect("live");
        assert_eq!(live.now.expect("now").label, label);

        let revealed = reveal();
        let open = shown(&conn, &snap);
        assert!(
            open.contains("diary.exe") && open.contains("reddit.com"),
            "{open}"
        );
        drop(revealed);
        assert_eq!(shown(&conn, &snap), covered);
    }
}

#[test]
fn covering_moves_no_time_out_of_the_day() {
    let (conn, snap) = hidden_history(None);
    let used = || {
        today_status(&conn, &TimeZone::UTC, snap.now_ms, Some(&snap), None)
            .expect("today")
            .used_ms
    };
    let covered = used();
    let _revealed = reveal();
    assert_eq!(used(), covered);
}
