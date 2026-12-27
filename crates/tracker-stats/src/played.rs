//! What played in the background (SPEC §9.2, the background card in
//! Detailed): the stretches of a day in the order they played.

use std::collections::{BTreeMap, BTreeSet};

use jiff::tz::TimeZone;
use tracker_base::model::Layer;
use tracker_store::Result;

use crate::habits::owner_name;
use crate::range::day_of;
use crate::timeline::Piece;
use crate::union::Union;

/// A pause this short does not end a stretch.
const PAUSE_MS: i64 = 60_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stretch {
    pub from_ms: i64,
    pub to_ms: i64,
    pub layer: Layer,
    pub name: String,
    pub title: Option<String>,
}

/// The background stretches, in the order they began.
pub fn stretches(pieces: &[Piece]) -> Vec<Stretch> {
    let mut found: Vec<Stretch> = Vec::new();
    for piece in pieces.iter().filter(|p| p.layer != Layer::Main) {
        let name = owner_name(&piece.owner);
        let same = found
            .iter_mut()
            .rev()
            .find(|s| s.layer == piece.layer && s.name == name && s.title == piece.title);
        match same {
            Some(s) if piece.from_ms - s.to_ms <= PAUSE_MS => s.to_ms = s.to_ms.max(piece.to_ms),
            _ => found.push(Stretch {
                from_ms: piece.from_ms,
                to_ms: piece.to_ms,
                layer: piece.layer,
                name: name.to_owned(),
                title: piece.title.clone(),
            }),
        }
    }
    found.sort_by_key(|s| s.from_ms);
    found
}

/// What one source played in one way, over several days.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Source {
    pub layer: Layer,
    pub name: String,
    pub ms: i64,
    pub days: usize,
}

/// The sums per source and layer, the longest first.
pub fn sources(tz: &TimeZone, pieces: &[Piece], day_start_hour: u32) -> Result<Vec<Source>> {
    // The pieces of a layer come in the order they began.
    let mut sums: BTreeMap<(String, &str), (Layer, Union, BTreeSet<_>)> = BTreeMap::new();
    for piece in pieces.iter().filter(|p| p.layer != Layer::Main) {
        let key = (owner_name(&piece.owner).to_owned(), piece.layer.as_str());
        let empty = || (piece.layer, Union::default(), BTreeSet::new());
        let sum = sums.entry(key).or_insert_with(empty);
        sum.1.add(piece.from_ms, piece.to_ms);
        sum.2.insert(day_of(tz, piece.from_ms, day_start_hour)?);
    }
    let mut found: Vec<Source> = sums
        .into_iter()
        .map(|((name, _), (layer, union, days))| Source {
            layer,
            name,
            ms: union.ms(),
            days: days.len(),
        })
        .collect();
    found.sort_by(|a, b| b.ms.cmp(&a.ms).then_with(|| a.name.cmp(&b.name)));
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::strip::StripState;
    use crate::timeline::Owner;

    fn piece(from_ms: i64, to_ms: i64, layer: Layer) -> Piece {
        Piece {
            from_ms,
            to_ms,
            layer,
            state: StripState::Passive,
            owner: Owner::Site {
                domain: "example.com".into(),
            },
            title: None,
            url: None,
            activity_id: None,
            alias_id: None,
        }
    }

    #[test]
    fn short_pauses_stay_within_a_stretch_and_sums_go_by_source() {
        let pieces = [
            piece(0, 10_000, Layer::BgAudio),
            piece(30_000, 40_000, Layer::BgAudio),
            piece(200_000, 210_000, Layer::BgAudio),
            piece(0, 5_000, Layer::Main),
            piece(5_000, 6_000, Layer::BgWatch),
        ];
        let got: Vec<_> = stretches(&pieces)
            .iter()
            .map(|s| (s.from_ms, s.to_ms, s.layer))
            .collect();
        assert_eq!(
            got,
            [
                (0, 40_000, Layer::BgAudio),
                (5_000, 6_000, Layer::BgWatch),
                (200_000, 210_000, Layer::BgAudio),
            ]
        );
        let sums = sources(&TimeZone::UTC, &pieces, 4).expect("sources");
        let got: Vec<_> = sums.iter().map(|s| (s.layer, s.ms, s.days)).collect();
        assert_eq!(
            got,
            [(Layer::BgAudio, 30_000, 1), (Layer::BgWatch, 1_000, 1)]
        );
    }
}
