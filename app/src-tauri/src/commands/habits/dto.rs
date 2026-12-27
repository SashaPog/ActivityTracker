//! What the Detailed cards get.

use std::collections::BTreeMap;

use serde::Serialize;
use tracker_base::model::Layer;
use tracker_stats::played::{Source, Stretch};
use tracker_stats::{GameSession, Run};

/// Something done for a while.
#[derive(Debug, Clone, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "Run"))]
pub struct RunDto {
    #[cfg_attr(test, ts(type = "number"))]
    pub start_ms: i64,
    #[cfg_attr(test, ts(type = "number"))]
    pub end_ms: i64,
    pub name: String,
    /// The color of the category it is named after, if it is one.
    pub color: Option<String>,
}

impl From<&Run> for RunDto {
    fn from(r: &Run) -> Self {
        Self {
            start_ms: r.from_ms,
            end_ms: r.to_ms,
            name: r.name.clone(),
            color: None,
        }
    }
}

/// How many of something there were in an hour or on a day.
#[derive(Debug, Clone, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "Count"))]
pub struct CountDto {
    /// "09:00", or a day.
    pub label: String,
    #[cfg_attr(test, ts(type = "number"))]
    pub count: u32,
}

fn counts(counted: BTreeMap<String, u32>) -> Vec<CountDto> {
    let dto = |(label, count)| CountDto { label, count };
    counted.into_iter().map(dto).collect()
}

#[derive(Debug, Clone, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "Focus"))]
pub struct FocusDto {
    /// In the order they began.
    pub sessions: Vec<RunDto>,
    #[cfg_attr(test, ts(type = "number"))]
    pub average_ms: i64,
    #[cfg_attr(test, ts(type = "number"))]
    pub longest_ms: i64,
    pub days: Vec<CountDto>,
}

impl FocusDto {
    pub fn new(
        sessions: Vec<Run>,
        days: BTreeMap<String, u32>,
        colors: &BTreeMap<String, String>,
    ) -> Self {
        let total: i64 = sessions.iter().map(Run::ms).sum();
        let count = i64::try_from(sessions.len().max(1)).unwrap_or(1);
        Self {
            average_ms: total / count,
            longest_ms: sessions.iter().map(Run::ms).max().unwrap_or(0),
            sessions: sessions
                .iter()
                .map(|r| RunDto {
                    color: colors.get(&r.name).cloned(),
                    ..RunDto::from(r)
                })
                .collect(),
            days: counts(days),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "Switches"))]
pub struct SwitchesDto {
    #[cfg_attr(test, ts(type = "number"))]
    pub total: u32,
    /// Per hour of used time.
    #[cfg_attr(test, ts(type = "number"))]
    pub per_hour: u32,
    /// By hour of a day, or by day of a longer range.
    pub by: Vec<CountDto>,
}

impl SwitchesDto {
    pub fn new(total: usize, used_ms: i64, by: BTreeMap<String, u32>) -> Self {
        let total = u32::try_from(total).unwrap_or(u32::MAX);
        let hours = used_ms.max(1) as f64 / 3_600_000.0;
        Self {
            total,
            per_hour: (f64::from(total) / hours.max(1.0)).round() as u32,
            by: counts(by),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "Heatmap"))]
pub struct HeatmapDto {
    /// Average used ms: Monday first, then by hour of the clock.
    #[cfg_attr(test, ts(type = "number[][]"))]
    pub days: Vec<Vec<i64>>,
    /// The hour a day of the tracker starts at.
    pub day_start_hour: u32,
    /// How many days of the range had data.
    pub days_with_data: u32,
}

#[derive(Debug, Clone, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "GameSession"))]
pub struct SessionDto {
    pub run: RunDto,
    #[cfg_attr(test, ts(type = "number"))]
    pub active_ms: i64,
    #[cfg_attr(test, ts(type = "number"))]
    pub passive_ms: i64,
    #[cfg_attr(test, ts(type = "number"))]
    pub afk_ms: i64,
}

#[derive(Debug, Clone, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "GameSessions"))]
pub struct SessionsDto {
    pub sessions: Vec<SessionDto>,
}

impl SessionsDto {
    pub fn new(sessions: &[GameSession]) -> Self {
        let dto = |s: &GameSession| SessionDto {
            run: RunDto::from(&s.run),
            active_ms: s.active_ms,
            passive_ms: s.passive_ms,
            afk_ms: s.afk_ms,
        };
        Self {
            sessions: sessions.iter().map(dto).collect(),
        }
    }
}

/// One stretch of a day, or one source over a longer range.
#[derive(Debug, Clone, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "PlayedRow"))]
pub struct PlayedRowDto {
    /// A visible video; else sound only.
    pub watching: bool,
    pub name: String,
    pub title: Option<String>,
    #[cfg_attr(test, ts(type = "number"))]
    pub ms: i64,
    /// Of a stretch of a day; else 0.
    #[cfg_attr(test, ts(type = "number"))]
    pub start_ms: i64,
    #[cfg_attr(test, ts(type = "number"))]
    pub end_ms: i64,
    /// Of a source of a longer range; else 0.
    #[cfg_attr(test, ts(type = "number"))]
    pub days: u32,
    /// A stretch that is still playing.
    pub playing: bool,
}

/// What ends this close to now is still playing: it is saved every 10 s.
const STILL_MS: i64 = 15_000;

#[derive(Debug, Clone, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "Played"))]
pub struct PlayedDto {
    pub stretches: Vec<PlayedRowDto>,
    pub sources: Vec<PlayedRowDto>,
}

impl PlayedDto {
    pub fn day(stretches: &[Stretch], sources: &[Source], now_ms: i64) -> Self {
        let dto = |s: &Stretch| PlayedRowDto {
            watching: s.layer == Layer::BgWatch,
            name: s.name.clone(),
            title: s.title.clone(),
            ms: s.to_ms - s.from_ms,
            start_ms: s.from_ms,
            end_ms: s.to_ms,
            days: 0,
            playing: now_ms - s.to_ms < STILL_MS,
        };
        Self {
            stretches: stretches.iter().map(dto).collect(),
            sources: Self::longer(sources).sources,
        }
    }

    pub fn longer(sources: &[Source]) -> Self {
        let dto = |s: &Source| PlayedRowDto {
            watching: s.layer == Layer::BgWatch,
            name: s.name.clone(),
            title: None,
            ms: s.ms,
            start_ms: 0,
            end_ms: 0,
            days: u32::try_from(s.days).unwrap_or(u32::MAX),
            playing: false,
        };
        Self {
            stretches: Vec::new(),
            sources: sources.iter().map(dto).collect(),
        }
    }
}
