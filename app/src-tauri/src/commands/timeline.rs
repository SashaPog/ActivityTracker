//! The timeline's command (SPEC §9.3): a day's segments with their names,
//! and with their categories while that module is on.

use jiff::tz::TimeZone;
use rusqlite::Connection;
use serde::Serialize;
use tauri::{AppHandle, Manager};
use tracker_base::model::Layer;
use tracker_base::modules::ModuleId;
use tracker_categories::Labels;
use tracker_stats::{self as stats, LiveStretch, Owner, Piece, TimeRange};
use tracker_store::settings::DAY_START_HOUR;

use super::stats::resolve_range;
use super::{CmdResult, RangeArg, StripBarDto, StripStateDto, blocking};
use crate::Tracker;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "TimelineLayer"))]
#[serde(rename_all = "snake_case")]
pub enum LayerDto {
    Main,
    BgWatch,
    BgAudio,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "TimelineKind"))]
#[serde(rename_all = "snake_case")]
pub enum KindDto {
    App,
    Site,
    Alias,
    Private,
    Nobody,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "TimelinePiece"))]
pub struct PieceDto {
    #[cfg_attr(test, ts(type = "number"))]
    pub start_ms: i64,
    #[cfg_attr(test, ts(type = "number"))]
    pub end_ms: i64,
    pub layer: LayerDto,
    pub state: StripStateDto,
    pub kind: KindDto,
    pub name: String,
    /// The exe or the domain; empty for the other kinds.
    pub value: String,
    pub title: Option<String>,
    pub url: Option<String>,
    /// `null` with the categories module off, and for time without names.
    #[cfg_attr(test, ts(type = "number | null"))]
    pub category: Option<i64>,
    #[cfg_attr(test, ts(type = "number | null"))]
    pub level: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "Timeline"))]
pub struct TimelineDto {
    pub range: TimeRange,
    pub pieces: Vec<PieceDto>,
}

/// The kind, the name and the value of a piece.
fn named(owner: Owner) -> (KindDto, String, String) {
    match owner {
        Owner::App { exe, name, .. } => (KindDto::App, name, exe),
        Owner::Site { domain } => (KindDto::Site, domain.clone(), domain),
        Owner::Alias { name } => (KindDto::Alias, name, String::new()),
        Owner::Private => (KindDto::Private, "Private time".into(), String::new()),
        Owner::Nobody => (KindDto::Nobody, String::new(), String::new()),
    }
}

fn dto(piece: Piece, labels: Option<&Labels>, detail: bool) -> PieceDto {
    let label = labels.and_then(|l| l.of(piece.activity_id, piece.alias_id));
    let (kind, name, value) = named(piece.owner);
    PieceDto {
        start_ms: piece.from_ms,
        end_ms: piece.to_ms,
        layer: match piece.layer {
            Layer::Main => LayerDto::Main,
            Layer::BgWatch => LayerDto::BgWatch,
            Layer::BgAudio => LayerDto::BgAudio,
        },
        state: piece.state.into(),
        kind,
        name,
        value,
        title: piece.title.filter(|_| detail),
        url: piece.url.filter(|_| detail),
        category: label.and_then(|l| l.0).map(|c| c.0),
        level: label.map(|l| l.1.level()),
    }
}

impl From<LiveStretch> for PieceDto {
    /// Without its category, which is found when the time is stored.
    fn from(s: LiveStretch) -> Self {
        let bar = StripBarDto::from(s.bar);
        let (kind, name, value) = named(s.owner);
        Self {
            start_ms: bar.start_ms,
            end_ms: bar.end_ms,
            layer: LayerDto::Main,
            state: bar.state,
            kind,
            name,
            value,
            title: None,
            url: None,
            category: None,
            level: None,
        }
    }
}

/// `detail`: whether addresses and titles may be shown.
fn timeline(
    conn: &Connection,
    range: TimeRange,
    labels: Option<&Labels>,
    detail: bool,
) -> CmdResult<TimelineDto> {
    let pieces = stats::timeline(conn, range)?;
    Ok(TimelineDto {
        range,
        pieces: pieces.into_iter().map(|p| dto(p, labels, detail)).collect(),
    })
}

/// Resolves what is new, if the categories module is on.
async fn categorize(app: AppHandle) -> CmdResult<()> {
    blocking(app, |app| {
        let tracker = app.state::<Tracker>();
        let mut conn = tracker.writer()?;
        Ok(tracker_categories::update(&mut conn)?)
    })
    .await
}

#[tauri::command]
pub async fn stats_timeline(app: AppHandle, range: RangeArg) -> CmdResult<TimelineDto> {
    let on = crate::modules::require(&app, ModuleId::Categories).is_ok();
    if on {
        categorize(app.clone()).await?;
    }
    let handle = app.clone();
    super::query(app, move |conn| {
        let hour = DAY_START_HOUR.read(conn)?;
        let range = resolve_range(&range, &TimeZone::system(), hour)?;
        let labels = on.then(|| Labels::load(conn)).transpose()?;
        let detail = crate::lock::detail_allowed(&handle, conn)?;
        timeline(conn, range, labels.as_ref(), detail)
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_shown_only_where_details_may_be() {
        let conn = tracker_store::open_in_memory().expect("db");
        conn.execute_batch(
            "INSERT INTO apps (id, exe_name, first_seen_ms) VALUES (1, 'code.exe', 0); \
             INSERT INTO titles (id, text) VALUES (1, 'main.rs'); \
             INSERT INTO activities (id, app_id, title_id) VALUES (1, 1, 1); \
             INSERT INTO segments (start_ms, end_ms, state, app_id, title_id, activity_id) \
                 VALUES (0, 60, 'active', 1, 1, 1);",
        )
        .expect("fixture");
        let all = TimeRange {
            from_ms: 0,
            to_ms: 100,
        };
        let piece = |detail| {
            let found = timeline(&conn, all, None, detail).expect("timeline");
            found.pieces.into_iter().next().expect("a piece")
        };
        assert_eq!(piece(true).title.as_deref(), Some("main.rs"));
        assert_eq!(piece(false).title, None);
        assert_eq!(piece(false).value, "code.exe");
    }
}
