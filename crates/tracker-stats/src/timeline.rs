//! The timeline of a range (SPEC §9.3): the segments of every layer as they
//! may be shown, with their names. Neighbours that say the same are one
//! piece.

use rusqlite::{Connection, Row, params};
use tracker_base::model::{Layer, SampleKey};
use tracker_base::web::url::BROWSER_SITE;
use tracker_store::Result;

use crate::counted::{NAMED, counted};
use crate::range::TimeRange;
use crate::strip::{MERGE_GAP_MS, StripState};

const LAYERS: [Layer; 3] = [Layer::Main, Layer::BgWatch, Layer::BgAudio];

/// Whose time a piece is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Owner {
    App {
        exe: String,
        name: String,
        /// Of kind `game`.
        game: bool,
    },
    Site {
        domain: String,
    },
    Alias {
        name: String,
    },
    Private,
    /// Away, or desktop time.
    Nobody,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Piece {
    pub from_ms: i64,
    pub to_ms: i64,
    pub layer: Layer,
    pub state: StripState,
    pub owner: Owner,
    pub title: Option<String>,
    pub url: Option<String>,
    /// As stored, for a module that knows more about it; none of a name.
    pub activity_id: Option<i64>,
    pub alias_id: Option<i64>,
}

/// The first columns of a query over `c` and [`NAMED`], for [`owner`].
const OWNER: &str = "a.exe_name, a.display_name, ifnull(a.kind = 'browser', 0), s.domain, \
     al.name, c.private, ifnull(a.kind = 'game', 0)";

fn owner(r: &Row<'_>) -> rusqlite::Result<Owner> {
    let exe: Option<String> = r.get(0)?;
    let display: Option<String> = r.get(1)?;
    let browser: bool = r.get(2)?;
    let domain: Option<String> = r.get(3)?;
    let alias: Option<String> = r.get(4)?;
    let private: bool = r.get(5)?;
    let domain = domain.filter(|d| browser && d != BROWSER_SITE);
    Ok(match (private, alias, domain, exe) {
        (true, ..) => Owner::Private,
        (false, Some(name), ..) => Owner::Alias { name },
        (false, None, Some(domain), _) => Owner::Site { domain },
        (false, None, None, Some(exe)) => Owner::App {
            name: display.unwrap_or_else(|| exe.clone()),
            exe,
            game: r.get(6)?,
        },
        (false, None, None, None) => Owner::Nobody,
    })
}

/// Whose time `key` is, for time that is not stored yet.
pub(crate) fn owner_of(conn: &Connection, key: &SampleKey) -> Result<Owner> {
    let sql = format!(
        "SELECT {OWNER} FROM (SELECT ?1 AS app_id, ?2 AS site_id, ?3 AS alias_id, \
         ?4 AS private, NULL AS url_id, NULL AS title_id) c {NAMED}"
    );
    // An alias never falls back to what is behind it.
    let open = key.alias_id.is_none();
    let ids = params![
        key.app_id.filter(|_| open).map(|i| i.0),
        key.site_id.filter(|_| open).map(|i| i.0),
        key.alias_id.map(|i| i.0),
        key.private,
    ];
    Ok(conn.prepare_cached(&sql)?.query_row(ids, owner)?)
}

fn read(r: &Row<'_>, layer: Layer) -> Result<Piece> {
    let state: String = r.get(9)?;
    Ok(Piece {
        from_ms: r.get(7)?,
        to_ms: r.get(8)?,
        layer,
        state: StripState::from_row(&state, r.get(10)?)?,
        owner: owner(r)?,
        url: r.get(11)?,
        title: r.get(12)?,
        activity_id: r.get(13)?,
        alias_id: r.get(14)?,
    })
}

/// Lengthens the last piece by `next` if they say the same.
fn push(pieces: &mut Vec<Piece>, next: Piece) {
    if next.to_ms <= next.from_ms {
        return;
    }
    if let Some(last) = pieces.last_mut() {
        let joined = Piece {
            from_ms: last.from_ms,
            to_ms: last.to_ms.max(next.to_ms),
            ..next.clone()
        };
        let same = Piece {
            to_ms: joined.to_ms,
            ..last.clone()
        } == joined;
        if same && next.from_ms - last.to_ms <= MERGE_GAP_MS {
            last.to_ms = joined.to_ms;
            return;
        }
    }
    pieces.push(next);
}

fn layer_pieces(conn: &Connection, range: TimeRange, layer: Layer) -> Result<Vec<Piece>> {
    let sql = format!(
        "WITH {} \
         SELECT {OWNER}, c.from_ms, c.to_ms, c.state, c.nobody, u.url, t.text, \
                c.activity_id, c.stored_alias_id \
         FROM counted c {NAMED} \
         ORDER BY c.from_ms, c.to_ms",
        counted(layer)
    );
    let mut stmt = conn.prepare_cached(&sql)?;
    let mut rows = stmt.query(params![range.from_ms, range.to_ms])?;
    let mut pieces = Vec::new();
    while let Some(r) = rows.next()? {
        push(&mut pieces, read(r, layer)?);
    }
    Ok(pieces)
}

/// The pieces of `range`, the `main` layer first, each layer in time order.
pub fn timeline(conn: &Connection, range: TimeRange) -> Result<Vec<Piece>> {
    let mut pieces = Vec::new();
    for layer in LAYERS {
        pieces.extend(layer_pieces(conn, range, layer)?);
    }
    Ok(pieces)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixture::*;

    #[test]
    fn neighbours_that_say_the_same_are_one_piece_on_each_layer() {
        let conn = db();
        Seg::new(0, 1_000, "active").app(APP).insert(&conn);
        Seg::new(1_100, 2_000, "active").app(APP).insert(&conn);
        Seg::new(2_000, 3_000, "afk").app(APP).insert(&conn);
        Seg::new(0, 3_000, "passive")
            .app(APP)
            .layer("bg_audio")
            .insert(&conn);
        let all = TimeRange {
            from_ms: 500,
            to_ms: 2_500,
        };
        let got: Vec<_> = timeline(&conn, all)
            .expect("timeline")
            .into_iter()
            .map(|p| (p.layer, p.from_ms, p.to_ms, p.state))
            .collect();
        assert_eq!(
            got,
            [
                (Layer::Main, 500, 2_000, StripState::Active),
                (Layer::Main, 2_000, 2_500, StripState::Afk),
                (Layer::BgAudio, 500, 2_500, StripState::Passive),
            ]
        );
    }
}
