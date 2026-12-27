//! The detailed version's extra parts.

use std::collections::HashMap;

use rusqlite::Connection;
use tracker_stats::range::DayKey;
use tracker_stats::{
    Block, Piece, TimeRange, TopEntry, TopKey, game_sessions, heatmap, stats_top, switches,
};
use tracker_store::Result;

use crate::model::{ReportBlock, ReportDetail, ReportRow, ReportSession, ReportTotals, RowKind};
use crate::{Request, Weeks};

/// Entries of a block in the report.
const TOP: u32 = 10;

/// More than a week of one block has.
const ALL: u32 = 10_000;

const BLOCKS: [Block; 3] = [Block::Browser, Block::Apps, Block::Games];

fn name(entry: &TopEntry) -> String {
    match (&entry.name, &entry.key) {
        (Some(name), _) => name.clone(),
        (None, TopKey::Site(domain)) => domain.clone(),
        (None, TopKey::NoSite) => "No site data".to_owned(),
        (None, _) => "Private time".to_owned(),
    }
}

fn kind(key: &TopKey) -> RowKind {
    match key {
        TopKey::App(_) | TopKey::Alias(_) => RowKind::App,
        TopKey::Site(_) => RowKind::Site,
        TopKey::Private => RowKind::Private,
        TopKey::NoSite => RowKind::NoSite,
    }
}

fn block(conn: &Connection, weeks: &Weeks, block: Block) -> Result<ReportBlock> {
    let before: HashMap<String, i64> = stats_top(conn, weeks.before, block, ALL)?
        .entries
        .iter()
        .map(|e| (e.key.id(), e.used_ms()))
        .collect();
    let entries = stats_top(conn, weeks.range, block, TOP)?
        .entries
        .iter()
        .map(|e| ReportRow {
            name: name(e),
            color: None,
            ms: e.used_ms(),
            before_ms: before.get(&e.key.id()).copied().unwrap_or(0),
            kind: Some(kind(&e.key)),
        })
        .collect();
    Ok(ReportBlock {
        block: block.as_str().to_owned(),
        entries,
    })
}

fn switches_per_day(pieces: &[Piece], days: &[(DayKey, TimeRange)]) -> Vec<u32> {
    let at = switches(pieces);
    days.iter()
        .map(|(_, range)| {
            let of_day = at
                .iter()
                .filter(|t| (range.from_ms..range.to_ms).contains(t));
            u32::try_from(of_day.count()).unwrap_or(u32::MAX)
        })
        .collect()
}

fn sessions(pieces: &[Piece]) -> Vec<ReportSession> {
    game_sessions(pieces)
        .into_iter()
        .map(|s| ReportSession {
            name: s.run.name,
            start_ms: s.run.from_ms,
            end_ms: s.run.to_ms,
            time: ReportTotals {
                used_ms: s.active_ms + s.passive_ms + s.afk_ms,
                active_ms: s.active_ms,
                passive_ms: s.passive_ms,
                afk_ms: s.afk_ms,
            },
        })
        .collect()
}

pub(crate) fn of(
    conn: &Connection,
    request: &Request,
    weeks: &Weeks,
    days: &[(DayKey, TimeRange)],
    pieces: &[Piece],
) -> Result<ReportDetail> {
    let (heat, _) = heatmap(&request.tz, pieces, request.day_start_hour)?;
    Ok(ReportDetail {
        blocks: BLOCKS
            .iter()
            .map(|&b| block(conn, weeks, b))
            .collect::<Result<_>>()?,
        sessions: sessions(pieces),
        heat: heat.iter().map(|day| day.to_vec()).collect(),
        switches: switches_per_day(pieces, days),
    })
}
