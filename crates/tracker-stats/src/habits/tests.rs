use super::*;

const MIN: i64 = 60_000;

/// A piece of the main layer from minute `from` to minute `to`.
fn piece(from: f64, to: f64, name: &str, state: StripState) -> Piece {
    let at = |m: f64| (m * MIN as f64) as i64;
    Piece {
        from_ms: at(from),
        to_ms: at(to),
        layer: Layer::Main,
        state,
        owner: Owner::App {
            exe: format!("{name}.exe"),
            name: name.into(),
            game: name == "game",
        },
        title: None,
        url: None,
        activity_id: None,
        alias_id: None,
    }
}

fn active(from: f64, to: f64, name: &str) -> Piece {
    piece(from, to, name, StripState::Active)
}

fn spans(runs: &[Run]) -> Vec<(i64, i64, &str)> {
    runs.iter()
        .map(|r| (r.from_ms / MIN, r.to_ms / MIN, r.name.as_str()))
        .collect()
}

fn focus(pieces: &[Piece]) -> Vec<Run> {
    focus_sessions(pieces, |p| owner_name(&p.owner).to_owned())
}

#[test]
fn a_short_interruption_does_not_end_a_focus_session() {
    let pieces = [
        active(0.0, 15.0, "code"),
        active(15.0, 15.4, "mail"),
        active(15.4, 30.0, "code"),
        // Longer than 30 s: it runs from here on, for 40 minutes.
        active(30.0, 31.0, "mail"),
        active(31.0, 70.0, "mail"),
        active(70.0, 80.0, "code"),
    ];
    assert_eq!(spans(&focus(&pieces)), [(0, 30, "code"), (30, 70, "mail")]);
}

#[test]
fn afk_ends_a_focus_session() {
    let pieces = [
        active(0.0, 20.0, "code"),
        piece(20.0, 22.0, "code", StripState::Afk),
        active(22.0, 40.0, "code"),
    ];
    assert!(focus(&pieces).is_empty());
    let passive = [
        active(0.0, 20.0, "code"),
        piece(20.0, 30.0, "code", StripState::Passive),
    ];
    assert_eq!(spans(&focus(&passive)), [(0, 30, "code")]);
}

#[test]
fn a_switch_counts_once_the_new_app_stays() {
    let pieces = [
        active(0.0, 1.0, "code"),
        // 3 s: not a switch.
        active(1.0, 1.05, "mail"),
        active(1.05, 2.0, "code"),
        active(2.0, 3.0, "mail"),
        active(3.0, 4.0, "mail"),
        active(4.0, 5.0, "code"),
    ];
    assert_eq!(switches(&pieces), [2 * MIN, 4 * MIN]);
}

#[test]
fn a_switch_counts_the_whole_stay_whatever_the_title_did() {
    let s = 1.0 / 60.0;
    let pieces = [
        active(0.0, 1.0, "code"),
        // Nine seconds under three titles, none of them for five.
        active(1.0, 1.0 + 3.0 * s, "mail"),
        active(1.0 + 3.0 * s, 1.0 + 6.0 * s, "mail"),
        active(1.0 + 6.0 * s, 1.0 + 9.0 * s, "mail"),
        active(2.0, 3.0, "code"),
        // Twice three seconds, but not in a row.
        active(3.0, 3.0 + 3.0 * s, "mail"),
        active(3.0 + 3.0 * s, 4.0, "code"),
        active(4.0, 4.0 + 3.0 * s, "mail"),
    ];
    assert_eq!(switches(&pieces), [MIN, 2 * MIN]);
}

#[test]
fn a_game_session_goes_over_short_gaps_and_keeps_its_states() {
    let pieces = [
        active(0.0, 10.0, "game"),
        piece(10.0, 12.0, "game", StripState::Afk),
        active(12.0, 13.0, "mail"),
        active(14.0, 20.0, "game"),
        active(30.0, 40.0, "game"),
    ];
    let got = game_sessions(&pieces);
    assert_eq!(got.len(), 2);
    assert_eq!(
        (got[0].run.ms(), got[0].active_ms, got[0].afk_ms),
        (20 * MIN, 16 * MIN, 2 * MIN)
    );
    assert_eq!(got[1].run.ms(), 10 * MIN);
}
