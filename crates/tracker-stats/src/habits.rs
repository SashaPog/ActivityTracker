//! Focus sessions, switching between apps and game sessions (SPEC §8),
//! computed from the `main` pieces of [`timeline`](crate::timeline()).

use tracker_base::model::Layer;

use crate::strip::StripState;
use crate::timeline::{Owner, Piece};

/// An interruption this short does not end a focus session.
const INTERRUPTION_MS: i64 = 30_000;

/// The shortest run that is a focus session.
pub const FOCUS_MIN_MS: i64 = 25 * 60_000;

/// How long the new app or site must last for a switch to count.
const SWITCH_MIN_MS: i64 = 5_000;

/// A game's segments closer than this are one session.
const GAME_GAP_MS: i64 = 5 * 60_000;

/// One thing done for a while: `[from_ms, to_ms)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Run {
    pub from_ms: i64,
    pub to_ms: i64,
    /// What it was: the key the caller grouped by, or the game.
    pub name: String,
}

impl Run {
    pub fn ms(&self) -> i64 {
        self.to_ms - self.from_ms
    }
}

fn main_pieces(pieces: &[Piece]) -> impl Iterator<Item = &Piece> {
    pieces.iter().filter(|p| p.layer == Layer::Main)
}

/// Used time with a name, the PC in use.
fn used(p: &Piece) -> bool {
    p.state != StripState::Away && p.owner != Owner::Nobody
}

/// The app, site or alias of a piece: what a switch changes.
pub fn owner_name(owner: &Owner) -> &str {
    match owner {
        Owner::App { name, .. } | Owner::Alias { name } => name,
        Owner::Site { domain } => domain,
        Owner::Private => "Private time",
        Owner::Nobody => "",
    }
}

/// The run so far, and what may take its place.
#[derive(Default)]
struct Focus {
    run: Option<Run>,
    next: Option<Run>,
    found: Vec<Run>,
}

impl Focus {
    fn end(&mut self) {
        if let Some(run) = self.run.take().filter(|r| r.ms() >= FOCUS_MIN_MS) {
            self.found.push(run);
        }
    }

    fn break_off(&mut self) {
        self.end();
        self.next = None;
    }

    fn take(&mut self, piece: &Piece, name: String) {
        let part = Run {
            from_ms: piece.from_ms,
            to_ms: piece.to_ms,
            name,
        };
        let Some(run) = self.run.as_mut() else {
            self.run = Some(part);
            return;
        };
        if run.name == part.name && part.from_ms - run.to_ms <= INTERRUPTION_MS {
            run.to_ms = part.to_ms;
            self.next = None;
            return;
        }
        match self.next.as_mut() {
            Some(next) if next.name == part.name => next.to_ms = part.to_ms,
            _ => self.next = Some(part),
        }
        // The interruption has lasted too long: what came instead runs now.
        if self
            .next
            .as_ref()
            .is_some_and(|n| n.to_ms - run.to_ms > INTERRUPTION_MS)
        {
            self.end();
            self.run = self.next.take();
        }
    }
}

/// The focus sessions: runs of active or passive time under one key, of at
/// least [`FOCUS_MIN_MS`]. AFK ends one, and so does anything longer than
/// 30 s of something else.
pub fn focus_sessions(pieces: &[Piece], key: impl Fn(&Piece) -> String) -> Vec<Run> {
    let mut focus = Focus::default();
    for piece in main_pieces(pieces) {
        match piece.state {
            StripState::Active | StripState::Passive if used(piece) => {
                focus.take(piece, key(piece));
            }
            StripState::Afk => focus.break_off(),
            _ => {}
        }
    }
    focus.end();
    focus.found
}

/// The instants at which the app, or for a browser the site, changed to
/// another that then lasted at least 5 s, whatever its titles and states.
pub fn switches(pieces: &[Piece]) -> Vec<i64> {
    let mut found = Vec::new();
    let mut last: Option<&str> = None;
    // The stay in one app or site: its name, its start and its time so far.
    let mut stay: Option<(&str, i64, i64)> = None;
    for piece in main_pieces(pieces).filter(|p| used(p)) {
        let name = owner_name(&piece.owner);
        let (from_ms, before_ms) = match stay {
            Some((same, from_ms, ms)) if same == name => (from_ms, ms),
            _ => (piece.from_ms, 0),
        };
        let ms = before_ms + piece.to_ms - piece.from_ms;
        stay = Some((name, from_ms, ms));
        if last == Some(name) || ms < SWITCH_MIN_MS {
            continue;
        }
        if last.is_some() {
            found.push(from_ms);
        }
        last = Some(name);
    }
    found
}

/// One sitting of a game.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameSession {
    pub run: Run,
    pub active_ms: i64,
    pub passive_ms: i64,
    pub afk_ms: i64,
}

fn add_state(session: &mut GameSession, piece: &Piece) {
    let ms = piece.to_ms - piece.from_ms;
    match piece.state {
        StripState::Active => session.active_ms += ms,
        StripState::Passive => session.passive_ms += ms,
        StripState::Afk => session.afk_ms += ms,
        StripState::Away | StripState::Desktop => {}
    }
}

/// The sessions of every game, in the order they began.
pub fn game_sessions(pieces: &[Piece]) -> Vec<GameSession> {
    let mut found: Vec<GameSession> = Vec::new();
    for piece in main_pieces(pieces).filter(|p| used(p)) {
        let Owner::App {
            name, game: true, ..
        } = &piece.owner
        else {
            continue;
        };
        let open = found
            .iter_mut()
            .rev()
            .find(|s| &s.run.name == name && piece.from_ms - s.run.to_ms < GAME_GAP_MS);
        if let Some(session) = open {
            session.run.to_ms = piece.to_ms;
            add_state(session, piece);
            continue;
        }
        let mut session = GameSession {
            run: Run {
                from_ms: piece.from_ms,
                to_ms: piece.to_ms,
                name: name.clone(),
            },
            active_ms: 0,
            passive_ms: 0,
            afk_ms: 0,
        };
        add_state(&mut session, piece);
        found.push(session);
    }
    found
}

#[cfg(test)]
mod tests;
