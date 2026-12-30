//! The commands of the Detailed cards (SPEC §8, §9.2): focus sessions,
//! switching between apps, when the PC is used, game sessions and what
//! played in the background. Each card asks for its own.

mod dto;
mod pieces;

pub use dto::{FocusDto, HeatmapDto, PlayedDto, SessionsDto, SwitchesDto};

use std::collections::BTreeMap;
use std::sync::{Arc, LazyLock};

use jiff::Timestamp;
use jiff::tz::TimeZone;
use rusqlite::Connection;
use tauri::{AppHandle, Manager};
use tracker_base::modules::ModuleId;
use tracker_categories::{Category, Labels, Tree};
use tracker_stats::{self as stats, Piece, TimeRange};
use tracker_store::settings::DAY_START_HOUR;

use super::stats::resolve_range;
use super::{CmdResult, RangeArg, blocking};
use crate::Tracker;
use pieces::PieceCache;

/// Shared by the cards, which all read on the statistics connection.
static PIECES: LazyLock<PieceCache> = LazyLock::new(PieceCache::default);

/// A range as resolved, and what lies in it.
struct Read {
    tz: TimeZone,
    hour: u32,
    range: TimeRange,
    pieces: Arc<Vec<Piece>>,
}

impl Read {
    fn new(conn: &Connection, range: &RangeArg, tz: TimeZone) -> CmdResult<Self> {
        let hour = DAY_START_HOUR.read(conn)?;
        let range = resolve_range(range, &tz, hour)?;
        let pieces = PIECES.read(conn, range)?;
        Ok(Self {
            tz,
            hour,
            range,
            pieces,
        })
    }

    /// Whether the range is at most one day.
    fn one_day(&self) -> bool {
        self.range.to_ms - self.range.from_ms <= 25 * 3_600_000
    }

    fn day_of(&self, ms: i64) -> CmdResult<String> {
        Ok(stats::day_of(&self.tz, ms, self.hour)?.to_string())
    }
}

/// How focus sessions are told apart: by category while there are
/// categories, else (and for what has none) by app or site.
struct Keys {
    categories: Option<(Labels, Tree)>,
}

impl Keys {
    fn load(conn: &Connection, on: bool) -> CmdResult<Self> {
        let categories = on
            .then(|| Ok::<_, tracker_store::StoreError>((Labels::load(conn)?, Tree::load(conn)?)))
            .transpose()?;
        Ok(Self { categories })
    }

    /// The piece's category, if it has one.
    fn category(&self, piece: &Piece) -> Option<&Category> {
        let (labels, tree) = self.categories.as_ref()?;
        tree.category(labels.of(piece.activity_id, piece.alias_id)?.0?)
    }

    fn of(&self, piece: &Piece) -> String {
        let name = self.category(piece).map(|c| c.name.clone());
        name.unwrap_or_else(|| stats::owner_name(&piece.owner).to_owned())
    }

    /// The color of each category these pieces belong to, by its name.
    fn colors(&self, pieces: &[Piece]) -> BTreeMap<String, String> {
        pieces
            .iter()
            .filter_map(|p| self.category(p))
            .map(|c| (c.name.clone(), c.color.clone()))
            .collect()
    }
}

async fn run<T: Send + 'static>(
    app: AppHandle,
    range: RangeArg,
    work: impl FnOnce(&Connection, &Read) -> CmdResult<T> + Send + 'static,
) -> CmdResult<T> {
    super::query(app, move |conn| {
        let read = Read::new(conn, &range, TimeZone::system())?;
        work(conn, &read)
    })
    .await
}

/// Whether the categories module is on, with what is new resolved.
pub(super) async fn categories(app: &AppHandle) -> CmdResult<bool> {
    let on = crate::modules::require(app, ModuleId::Categories).is_ok();
    if on {
        blocking(app.clone(), |app| {
            let tracker = app.state::<Tracker>();
            let mut conn = tracker.writer()?;
            Ok(tracker_categories::update(&mut conn)?)
        })
        .await?;
    }
    Ok(on)
}

#[tauri::command]
pub async fn stats_focus(app: AppHandle, range: RangeArg) -> CmdResult<FocusDto> {
    let on = categories(&app).await?;
    run(app, range, move |conn, read| {
        let keys = Keys::load(conn, on)?;
        let sessions = stats::focus_sessions(&read.pieces, |p| keys.of(p));
        let mut days = BTreeMap::new();
        for s in &sessions {
            *days.entry(read.day_of(s.from_ms)?).or_insert(0) += 1;
        }
        Ok(FocusDto::new(sessions, days, &keys.colors(&read.pieces)))
    })
    .await
}

/// Switches by the hour of one day, or by the day of a longer range.
fn switches_of(read: &Read) -> CmdResult<SwitchesDto> {
    let switches = stats::switches(&read.pieces);
    let mut counts = BTreeMap::new();
    for at in &switches {
        let label = if read.one_day() {
            let instant = Timestamp::from_millisecond(*at)
                .map_err(|e| super::CommandError::Internal(e.to_string()))?;
            format!("{:02}:00", read.tz.to_datetime(instant).hour())
        } else {
            read.day_of(*at)?
        };
        *counts.entry(label).or_insert(0) += 1;
    }
    let used: i64 = read
        .pieces
        .iter()
        .filter(|p| p.layer == tracker_base::model::Layer::Main)
        .filter(|p| p.owner != stats::Owner::Nobody)
        .map(|p| p.to_ms - p.from_ms)
        .sum();
    Ok(SwitchesDto::new(switches.len(), used, counts))
}

#[tauri::command]
pub async fn stats_switches(app: AppHandle, range: RangeArg) -> CmdResult<SwitchesDto> {
    run(app, range, |_, read| switches_of(read)).await
}

#[tauri::command]
pub async fn stats_heatmap(app: AppHandle, range: RangeArg) -> CmdResult<HeatmapDto> {
    run(app, range, |_, read| {
        let (heat, days) = stats::heatmap(&read.tz, &read.pieces, read.hour)?;
        Ok(HeatmapDto {
            days: heat.iter().map(|day| day.to_vec()).collect(),
            day_start_hour: read.hour,
            days_with_data: u32::try_from(days).unwrap_or(u32::MAX),
        })
    })
    .await
}

#[tauri::command]
pub async fn stats_game_sessions(app: AppHandle, range: RangeArg) -> CmdResult<SessionsDto> {
    run(app, range, |_, read| {
        Ok(SessionsDto::new(&stats::game_sessions(&read.pieces)))
    })
    .await
}

/// `detail`: whether window and page titles may be shown.
fn played_of(mut read: Read, detail: bool) -> CmdResult<PlayedDto> {
    if !detail {
        Arc::make_mut(&mut read.pieces)
            .iter_mut()
            .for_each(|p| p.title = None);
    }
    let sources = stats::played::sources(&read.tz, &read.pieces, read.hour)?;
    if read.one_day() {
        let now = Timestamp::now().as_millisecond();
        let stretches = stats::played::stretches(&read.pieces);
        return Ok(PlayedDto::day(&stretches, &sources, now));
    }
    Ok(PlayedDto::longer(&sources))
}

#[tauri::command]
pub async fn stats_played(app: AppHandle, range: RangeArg) -> CmdResult<PlayedDto> {
    let handle = app.clone();
    super::query(app, move |conn| {
        let detail = crate::lock::detail_allowed(&handle, conn)?;
        let read = Read::new(conn, &range, TimeZone::system())?;
        played_of(read, detail)
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switches_of_a_day_go_by_the_hour_and_titles_need_leave() {
        let conn = tracker_store::open_in_memory().expect("db");
        conn.execute_batch(
            "INSERT INTO apps (id, exe_name, first_seen_ms) \
                 VALUES (1, 'a.exe', 0), (2, 'b.exe', 0); \
             INSERT INTO titles (id, text) VALUES (1, 'a song'); \
             INSERT INTO segments (start_ms, end_ms, state, app_id, title_id, layer) VALUES \
                 (3600000, 3660000, 'active', 1, NULL, 'main'), \
                 (3660000, 3720000, 'active', 2, NULL, 'main'), \
                 (3600000, 3660000, 'passive', 1, 1, 'bg_audio');",
        )
        .expect("fixture");
        let range = RangeArg::Ms {
            from_ms: 0,
            to_ms: 7_200_000,
        };
        let read = || Read::new(&conn, &range, TimeZone::UTC).expect("read");
        let switches = switches_of(&read()).expect("switches");
        assert_eq!(
            (switches.total, switches.by[0].label.as_str()),
            (1, "01:00")
        );
        let title = |detail| {
            let played = played_of(read(), detail).expect("played");
            played.stretches[0].title.clone()
        };
        assert_eq!(title(true).as_deref(), Some("a song"));
        assert_eq!(title(false), None);
    }
}
