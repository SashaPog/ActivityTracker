//! The commands of the privacy screen (SPEC §9.6), of the dashboard window
//! only. Seeing, changing and removing rules needs the PIN; adding one does
//! not.

use jiff::Timestamp;
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};
use tracker_base::model::{AliasId, RuleId};
use tracker_base::privacy::{Level, MatchType, Rule};
use tracker_engine::collector::PastChange;
use tracker_store::repo::{self, Found, RuleInput};

use super::{CmdResult, blocking};
use crate::Tracker;
use crate::lock;

#[derive(Debug, Clone, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "RuleInput"))]
pub struct RuleArg {
    pub match_type: MatchType,
    pub pattern: String,
    pub level: Level,
    pub alias: Option<String>,
    pub record_duration: bool,
}

impl From<RuleArg> for RuleInput {
    fn from(r: RuleArg) -> Self {
        Self {
            match_type: r.match_type,
            pattern: r.pattern,
            level: r.level,
            alias: r.alias,
            record_duration: r.record_duration,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "PrivacyRule"))]
pub struct RuleDto {
    #[cfg_attr(test, ts(type = "number"))]
    pub id: i64,
    pub match_type: MatchType,
    pub pattern: String,
    pub level: Level,
    pub alias: Option<String>,
    pub record_duration: bool,
}

#[derive(Debug, Clone, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "Alias"))]
pub struct AliasDto {
    #[cfg_attr(test, ts(type = "number"))]
    pub id: i64,
    pub name: String,
}

/// The privacy screen.
#[derive(Debug, Clone, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "PrivacyPage"))]
pub struct PrivacyDto {
    /// The rules are not given: the PIN is needed.
    pub locked: bool,
    pub rules: Vec<RuleDto>,
    pub aliases: Vec<AliasDto>,
}

#[derive(Debug, Clone, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "FoundInHistory"))]
pub struct FoundDto {
    pub match_type: MatchType,
    pub pattern: String,
}

impl From<Found> for FoundDto {
    fn from(f: Found) -> Self {
        Self {
            match_type: f.match_type,
            pattern: f.pattern,
        }
    }
}

fn rule_dtos<'a>(
    conn: &Connection,
    rules: impl Iterator<Item = &'a Rule>,
) -> CmdResult<Vec<RuleDto>> {
    let names = repo::aliases(conn)?;
    let name = |id: AliasId| names.iter().find(|a| a.0 == id).map(|a| a.1.clone());
    Ok(rules
        .map(|r| RuleDto {
            id: r.id.0,
            match_type: r.match_type,
            pattern: r.pattern.clone(),
            level: r.level,
            alias: r.alias.and_then(name),
            record_duration: r.record_duration,
        })
        .collect())
}

fn page(conn: &Connection, locked: bool) -> CmdResult<PrivacyDto> {
    let rules = if locked {
        Vec::new()
    } else {
        rule_dtos(conn, repo::privacy_rules(conn)?.iter())?
    };
    let aliases = repo::aliases(conn)?;
    Ok(PrivacyDto {
        locked,
        rules,
        aliases: aliases
            .into_iter()
            .map(|(id, name)| AliasDto { id: id.0, name })
            .collect(),
    })
}

/// Changes rules with the PIN's leave, and tells the tracker.
async fn protected(
    app: AppHandle,
    work: impl FnOnce(&mut Connection) -> CmdResult<()> + Send + 'static,
) -> CmdResult<()> {
    blocking(app, |app| {
        app.state::<Tracker>().change(|conn| {
            lock::require(app, conn)?;
            work(conn)
        })
    })
    .await
}

#[tauri::command]
pub async fn privacy_get(app: AppHandle) -> CmdResult<PrivacyDto> {
    blocking(app, |app| {
        let tracker = app.state::<Tracker>();
        let conn = tracker.stats_reader()?;
        let locked = !lock::allowed(app, &conn)?;
        page(&conn, locked)
    })
    .await
}

/// Adds a rule; with `apply_past` an Ignore or Alias rule also converts what
/// is recorded. Returns the number of segments converted.
#[tauri::command]
pub async fn privacy_add(app: AppHandle, rule: RuleArg, apply_past: bool) -> CmdResult<u32> {
    blocking(app, move |app| {
        let tracker = app.state::<Tracker>();
        let level = rule.level;
        let id = tracker.change(|conn| {
            let rule = repo::checked_rule(conn, &rule.into(), None)?;
            Ok(repo::add_rule(
                conn,
                &rule,
                Timestamp::now().as_millisecond(),
            )?)
        })?;
        if !apply_past || level == Level::Hidden {
            return Ok(0);
        }
        let changed = tracker.change_past(PastChange::Convert(vec![id]))?;
        Ok(u32::try_from(changed).unwrap_or(u32::MAX))
    })
    .await
}

#[tauri::command]
pub async fn privacy_update(app: AppHandle, id: i64, rule: RuleArg) -> CmdResult<()> {
    protected(app, move |conn| {
        let rule = repo::checked_rule(conn, &rule.into(), Some(RuleId(id)))?;
        Ok(repo::update_rule(conn, RuleId(id), &rule)?)
    })
    .await
}

/// With `restore` the past time of a deleted Alias rule goes back to its
/// site. Returns the number of segments given back.
#[tauri::command]
pub async fn privacy_delete(app: AppHandle, id: i64, restore: bool) -> CmdResult<u32> {
    blocking(app, move |app| {
        let tracker = app.state::<Tracker>();
        let rule = tracker.change(|conn| {
            lock::require(app, conn)?;
            let rules = repo::privacy_rules(conn)?;
            repo::delete_rule(conn, RuleId(id))?;
            Ok(rules.iter().find(|r| r.id == RuleId(id)).cloned())
        })?;
        let Some(rule) = rule.filter(|_| restore) else {
            return Ok(0);
        };
        let changed = tracker.change_past(PastChange::Restore(Box::new(rule)))?;
        Ok(u32::try_from(changed).unwrap_or(u32::MAX))
    })
    .await
}

/// The test box: the rules that match `text`, the winner first.
#[tauri::command]
pub async fn privacy_test(app: AppHandle, text: String) -> CmdResult<Vec<RuleDto>> {
    blocking(app, move |app| {
        let tracker = app.state::<Tracker>();
        let conn = tracker.stats_reader()?;
        lock::require(app, &conn)?;
        let rules = repo::test_rules(&conn, &text)?;
        rule_dtos(&conn, rules.iter())
    })
    .await
}

/// The search of the add form; without the PIN it finds no Hidden names.
#[tauri::command]
pub async fn privacy_search(app: AppHandle, text: String) -> CmdResult<Vec<FoundDto>> {
    super::query(app, move |conn| {
        let found = repo::search_history(conn, &text)?;
        Ok(found.into_iter().map(FoundDto::from).collect())
    })
    .await
}

/// The recorded time a rule for `pattern` would cover, in ms.
#[tauri::command]
pub async fn privacy_covers(
    app: AppHandle,
    match_type: MatchType,
    pattern: String,
) -> CmdResult<f64> {
    super::query(app, move |conn| {
        // Exact up to 285,000 years.
        Ok(repo::covered_ms(conn, match_type, &pattern)? as f64)
    })
    .await
}

#[tauri::command]
pub async fn alias_rename(app: AppHandle, id: i64, name: String) -> CmdResult<()> {
    protected(app, move |conn| {
        Ok(repo::rename_alias(conn, AliasId(id), &name)?)
    })
    .await
}

#[tauri::command]
pub async fn alias_delete(app: AppHandle, id: i64) -> CmdResult<()> {
    protected(app, move |conn| Ok(repo::delete_alias(conn, AliasId(id))?)).await
}

#[tauri::command]
pub async fn private_mode_get(app: AppHandle) -> CmdResult<bool> {
    blocking(app, |app| Ok(crate::quick::private_mode(app))).await
}

/// Turning it off needs the PIN.
#[tauri::command]
pub async fn private_mode_set(app: AppHandle, on: bool) -> CmdResult<()> {
    blocking(app, move |app| crate::quick::set_private_mode(app, on)).await
}

/// A rule window the dashboard is asked to open ("Hide this site").
#[derive(Debug, Clone, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "RuleRequest"))]
pub struct RuleRequestDto {
    /// The rule the site is under already, to edit instead of adding one.
    #[cfg_attr(test, ts(type = "number | null"))]
    pub rule_id: Option<i64>,
    /// The pattern of a new site rule.
    pub pattern: String,
}

/// The waiting rule window, once.
#[tauri::command]
pub async fn privacy_take_request(app: AppHandle) -> CmdResult<Option<RuleRequestDto>> {
    let request = app.state::<crate::quick::Requests>().take();
    Ok(request.map(|r| RuleRequestDto {
        rule_id: r.rule.map(|id| id.0),
        pattern: r.pattern,
    }))
}
