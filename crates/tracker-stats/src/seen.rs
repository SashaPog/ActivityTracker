//! What the passive and background lists are chosen from (task 7.12.4): the
//! apps and sites whose time was passive, or was recorded beside the window
//! in front.

use std::collections::HashMap;

use rusqlite::{Connection, params};
use tracker_base::model::{CountPart, Layer, PassiveReason};

use tracker_store::Result;

use crate::TimeRange;
use crate::counted::recorded;

/// Why an app's or a site's time was passive, or where it was recorded.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum How {
    /// Passive for this signal; in the order in which a tie is named.
    Mic,
    Video,
    Sound,
    Fullscreen,
    /// Beside the window in front, and it could be seen.
    OnScreen,
    /// Heard and not seen.
    SoundOnly,
}

/// One app, or site of the browser, and its time of `part` in a range.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seen {
    /// The site, or else the app.
    pub site: bool,
    pub id: i64,
    /// What most of that time was for.
    pub how: How,
    pub ms: i64,
}

/// The time per thing, and how much of it each way had.
#[derive(Default)]
struct Sum {
    ms: i64,
    ways: HashMap<How, i64>,
}

impl Sum {
    fn main_way(&self) -> Option<How> {
        let most = |(how, ms): &(&How, &i64)| (**ms, std::cmp::Reverse(**how));
        self.ways.iter().max_by_key(most).map(|(how, _)| *how)
    }
}

/// The ways one row of `layer` with `reason` counts for.
fn ways(layer: Layer, reason: PassiveReason) -> Vec<How> {
    match layer {
        Layer::BgWatch => vec![How::OnScreen],
        Layer::BgAudio => vec![How::SoundOnly],
        Layer::Main => [
            (PassiveReason::MIC, How::Mic),
            (PassiveReason::VIDEO, How::Video),
            (PassiveReason::AUDIO, How::Sound),
            (PassiveReason::FULLSCREEN, How::Fullscreen),
        ]
        .into_iter()
        .filter(|(bit, _)| reason.contains(*bit))
        .map(|(_, how)| how)
        .collect(),
    }
}

/// Adds the passive rows of one layer to `sums`. Hidden and private time
/// names nothing.
fn add_layer(
    conn: &Connection,
    range: TimeRange,
    layer: Layer,
    sums: &mut HashMap<(bool, i64), Sum>,
) -> Result<()> {
    let sql = format!(
        "WITH {} SELECT c.site_id, c.app_id, c.passive_reason, sum(c.dur) FROM counted c \
         WHERE c.state = 'passive' AND NOT c.private AND c.alias_id IS NULL \
           AND c.app_id IS NOT NULL GROUP BY 1, 2, 3",
        recorded(layer)
    );
    let mut stmt = conn.prepare_cached(&sql)?;
    let mut rows = stmt.query(params![range.from_ms, range.to_ms])?;
    while let Some(row) = rows.next()? {
        let site: Option<i64> = row.get(0)?;
        let key = match site {
            Some(id) => (true, id),
            None => (false, row.get(1)?),
        };
        let ms: i64 = row.get(3)?;
        let sum = sums.entry(key).or_default();
        sum.ms += ms;
        for how in ways(layer, PassiveReason(row.get(2)?)) {
            *sum.ways.entry(how).or_default() += ms;
        }
    }
    Ok(())
}

/// The apps and sites of `part` in `range`, the longest first.
pub fn seen(conn: &Connection, range: TimeRange, part: CountPart) -> Result<Vec<Seen>> {
    let layers: &[Layer] = match part {
        CountPart::Passive => &[Layer::Main],
        CountPart::Background => &[Layer::BgWatch, Layer::BgAudio],
    };
    let mut sums = HashMap::new();
    for &layer in layers {
        add_layer(conn, range, layer, &mut sums)?;
    }
    let mut out: Vec<Seen> = sums
        .into_iter()
        .filter_map(|((site, id), sum)| {
            let how = sum.main_way()?;
            Some(Seen {
                site,
                id,
                how,
                ms: sum.ms,
            })
        })
        .collect();
    out.sort_by_key(|s| (std::cmp::Reverse(s.ms), s.site, s.id));
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixture::{APP, MIN, Seg, db};

    fn range() -> TimeRange {
        TimeRange {
            from_ms: 0,
            to_ms: 100 * MIN,
        }
    }

    #[test]
    fn passive_time_names_its_longest_signal_and_the_background_its_layer() {
        let conn = db();
        let video = PassiveReason::VIDEO.0;
        Seg::new(0, 10 * MIN, "passive")
            .app(APP)
            .reason(video)
            .insert(&conn);
        let both = video | PassiveReason::MIC.0;
        Seg::new(10 * MIN, 12 * MIN, "passive")
            .app(APP)
            .reason(both)
            .insert(&conn);
        Seg::new(20 * MIN, 50 * MIN, "active").insert(&conn);
        let passive = seen(&conn, range(), CountPart::Passive).expect("seen");
        assert_eq!(passive.len(), 1);
        assert_eq!((passive[0].how, passive[0].ms), (How::Video, 12 * MIN));

        Seg::new(0, 3 * MIN, "passive")
            .app(APP)
            .layer("bg_audio")
            .insert(&conn);
        Seg::new(3 * MIN, 9 * MIN, "passive")
            .app(APP)
            .layer("bg_watch")
            .insert(&conn);
        let beside = seen(&conn, range(), CountPart::Background).expect("seen");
        assert_eq!(beside.len(), 1);
        assert_eq!((beside[0].how, beside[0].ms), (How::OnScreen, 9 * MIN));
    }
}
