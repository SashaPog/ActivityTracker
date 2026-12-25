use rusqlite::Connection;
use tracker_store::upsert_app;

use super::*;
use crate::fixture::{APP, MIN, Seg, db};

const DAY: TimeRange = TimeRange {
    from_ms: 0,
    to_ms: 1000 * MIN,
};

/// [`db`] with a second and a third app.
fn apps() -> (Connection, i64, i64) {
    let conn = db();
    let chat = upsert_app(&conn, "chat.exe", None, 0).expect("app").0;
    let mail = upsert_app(&conn, "mail.exe", None, 0).expect("app").0;
    (conn, chat, mail)
}

fn put(conn: &Connection, from: i64, to: i64, app: i64) {
    Seg::new(from * MIN, to * MIN, "active")
        .app(app)
        .insert(conn);
}

/// Each stretch as (from, to, its owners' ids) in minutes.
fn shape(conn: &Connection) -> Vec<(i64, i64, Vec<String>)> {
    let rail = day_rail(conn, DAY).expect("rail");
    let row = |s: Stretch| {
        let ids = s.items.iter().map(|i| i.key.id()).collect();
        (s.start_ms / MIN, s.end_ms / MIN, ids)
    };
    rail.stretches.into_iter().map(row).collect()
}

fn ids(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn a_run_under_30_minutes_joins_the_stretch_before() {
    let (conn, chat, mail) = apps();
    put(&conn, 0, 60, APP);
    put(&conn, 60, 89, chat);
    put(&conn, 89, 100, APP);
    put(&conn, 100, 130, mail);
    assert_eq!(
        shape(&conn),
        [
            (0, 100, ids(&["app:1", "app:2"])),
            (100, 130, ids(&["app:3"])),
        ]
    );
}

#[test]
fn away_and_a_gap_end_a_stretch_but_the_desktop_does_not() {
    let (conn, chat, _) = apps();
    put(&conn, 0, 40, APP);
    Seg::new(40 * MIN, 50 * MIN, "active").insert(&conn);
    put(&conn, 50, 55, chat);
    Seg::new(55 * MIN, 70 * MIN, "away").insert(&conn);
    put(&conn, 70, 75, chat);
    put(&conn, 90, 95, chat);
    assert_eq!(
        shape(&conn),
        [
            (0, 55, ids(&["app:1", "app:2"])),
            (70, 75, ids(&["app:2"])),
            (90, 95, ids(&["app:2"])),
        ]
    );
}

#[test]
fn private_and_alias_time_never_name_the_app() {
    let (conn, _, _) = apps();
    conn.execute("INSERT INTO aliases (name) VALUES ('Reading')", [])
        .expect("alias");
    Seg::new(0, 40 * MIN, "active")
        .app(APP)
        .private()
        .insert(&conn);
    Seg::new(40 * MIN, 80 * MIN, "active")
        .app(APP)
        .alias(1)
        .insert(&conn);
    let rail = day_rail(&conn, DAY).expect("rail");
    let names: Vec<_> = rail
        .stretches
        .iter()
        .flat_map(|s| s.items.iter().map(|i| (i.key.id(), i.name.clone())))
        .collect();
    assert_eq!(
        names,
        [
            ("private".to_owned(), None),
            ("alias:1".to_owned(), Some("Reading".to_owned())),
        ]
    );
}

#[test]
fn the_background_is_drawn_beside_close_pieces_as_one() {
    let (conn, _, _) = apps();
    let audio = |from: i64, to: i64| {
        Seg::new(from, to, "passive")
            .app(APP)
            .layer("bg_audio")
            .insert(&conn);
    };
    audio(0, 10 * MIN);
    audio(10 * MIN + 30_000, 20 * MIN);
    audio(30 * MIN, 31 * MIN);
    let spans = day_rail(&conn, DAY).expect("rail").background;
    let shape: Vec<_> = spans
        .iter()
        .map(|s| (s.start_ms / MIN, s.end_ms / MIN, s.watched))
        .collect();
    assert_eq!(shape, [(0, 20, false), (30, 31, false)]);
}
