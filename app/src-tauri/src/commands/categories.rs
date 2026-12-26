//! The commands of the categories screen and cards (SPEC §9.5), of the
//! dashboard window only. All of them answer `module_off` with the module
//! off.

mod dto;

pub use dto::{CategoriesDto, ChangeArg, EntryDto, OverviewDto, PreviewDto, RuleTestDto};
use dto::{CategoryAliasDto, CategoryDayDto, CategoryDto, CategoryRuleDto, ConflictDto};

use jiff::Timestamp;
use jiff::tz::TimeZone;
use rusqlite::Connection;
use tauri::{AppHandle, Manager};
use tracker_base::model::{AliasId, AppKind, CategoryId};
use tracker_base::modules::ModuleId;
use tracker_base::web::url::{BROWSER_SITE, Normalized, QueryAllowlist, normalize};
use tracker_categories::{self as categories, Subject, Tree};
use tracker_stats::{self as stats, TimeRange};
use tracker_store::settings::{DAY_START_HOUR, PRODUCTIVITY_LABELS, QUERY_ALLOWLIST};

use super::stats::{MAX_STRIP_DAYS, resolve_range};
use super::{CmdResult, RangeArg, blocking, query};
use crate::Tracker;

/// Most hits of the search in the history (SPEC §9.5).
const SEARCH_LIMIT: usize = 8;

fn allow(conn: &Connection) -> CmdResult<QueryAllowlist> {
    Ok(QueryAllowlist::with_setting(QUERY_ALLOWLIST.read(conn)?))
}

/// A query after what is new has been resolved.
async fn current<T: Send + 'static>(
    app: AppHandle,
    run: impl FnOnce(&Connection) -> CmdResult<T> + Send + 'static,
) -> CmdResult<T> {
    crate::modules::require(&app, ModuleId::Categories)?;
    blocking(app.clone(), |app| {
        let tracker = app.state::<Tracker>();
        let mut conn = tracker.writer()?;
        Ok(categories::update(&mut conn)?)
    })
    .await?;
    query(app, run).await
}

/// A change with the one write connection.
async fn write<T: Send + 'static>(
    app: AppHandle,
    run: impl FnOnce(&mut Connection) -> CmdResult<T> + Send + 'static,
) -> CmdResult<T> {
    crate::modules::require(&app, ModuleId::Categories)?;
    blocking(app, |app| {
        let tracker = app.state::<Tracker>();
        let mut conn = tracker.writer()?;
        run(&mut conn)
    })
    .await
}

/// The tree, the rules and what else the screen shows beside them.
fn page(conn: &Connection) -> CmdResult<CategoriesDto> {
    let tree = Tree::load(conn)?;
    let aliases = conn
        .prepare("SELECT id, name, category_id FROM aliases ORDER BY lower(name), id")
        .and_then(|mut s| {
            s.query_map([], |r| {
                Ok(CategoryAliasDto {
                    id: r.get(0)?,
                    name: r.get(1)?,
                    category: r.get(2)?,
                })
            })?
            .collect::<rusqlite::Result<Vec<_>>>()
        })
        .map_err(tracker_store::StoreError::from)?;
    Ok(CategoriesDto {
        categories: tree.categories.iter().map(CategoryDto::from).collect(),
        rules: tree.rules.iter().map(CategoryRuleDto::from).collect(),
        levels: PRODUCTIVITY_LABELS.read(conn)?,
        undo_steps: categories::undo_steps(conn)?,
        aliases,
        conflicts: categories::conflicts(conn)?
            .into_iter()
            .map(|(rule, loses_to)| ConflictDto { rule, loses_to })
            .collect(),
    })
}

#[tauri::command]
pub async fn categories_get(app: AppHandle) -> CmdResult<CategoriesDto> {
    current(app, page).await
}

#[tauri::command]
pub async fn categories_change(app: AppHandle, change: ChangeArg) -> CmdResult<()> {
    write(app, move |conn| {
        let allow = allow(conn)?;
        let now = Timestamp::now().as_millisecond();
        categories::save(conn, &change.into(), &allow, now)?;
        Ok(())
    })
    .await
}

/// What `change` would move; nothing is written.
#[tauri::command]
pub async fn categories_preview(app: AppHandle, change: ChangeArg) -> CmdResult<PreviewDto> {
    current(app, move |conn| {
        let found = categories::preview(conn, &change.into(), &allow(conn)?)?;
        Ok(PreviewDto::from(&found))
    })
    .await
}

/// Restores the rules before the last change; false if there is none.
#[tauri::command]
pub async fn categories_undo(app: AppHandle) -> CmdResult<bool> {
    write(app, |conn| Ok(categories::undo(conn)?)).await
}

/// Renames the five productivity levels.
#[tauri::command]
pub async fn categories_levels(app: AppHandle, names: Vec<String>) -> CmdResult<()> {
    write(app, move |conn| {
        PRODUCTIVITY_LABELS.write(conn, names)?;
        Ok(())
    })
    .await
}

fn set_alias_category(conn: &Connection, alias: AliasId, category: Option<i64>) -> CmdResult<()> {
    let tree = Tree::load(conn)?;
    if category.is_some_and(|c| tree.category(CategoryId(c)).is_none()) {
        return Err(tracker_base::Error::NotFound("category").into());
    }
    conn.execute(
        "UPDATE aliases SET category_id = ?1 WHERE id = ?2",
        rusqlite::params![category, alias.0],
    )
    .map_err(tracker_store::StoreError::from)?;
    Ok(())
}

/// The category of an alias, which its time takes (SPEC §5.3.1).
#[tauri::command]
pub async fn categories_alias(app: AppHandle, alias: i64, category: Option<i64>) -> CmdResult<()> {
    write(app, move |conn| {
        set_alias_category(conn, AliasId(alias), category)
    })
    .await
}

/// The days of `range` that have begun, if there are two or more.
fn days(
    conn: &Connection,
    tz: &TimeZone,
    range: TimeRange,
    hour: u32,
) -> CmdResult<Vec<CategoryDayDto>> {
    let now = Timestamp::now().as_millisecond();
    let days = stats::days_in(tz, range, hour, MAX_STRIP_DAYS)?.unwrap_or_default();
    if days.len() < 2 {
        return Ok(Vec::new());
    }
    days.into_iter()
        .filter(|(_, day)| day.from_ms <= now)
        .map(|(key, day)| {
            let shares = categories::shares(conn, day)?;
            Ok(CategoryDayDto::new(key.to_string(), &shares))
        })
        .collect()
}

fn overview(
    conn: &Connection,
    tz: &TimeZone,
    range: TimeRange,
    hour: u32,
) -> CmdResult<OverviewDto> {
    let shares = categories::shares(conn, range)?;
    let entries = categories::entries(conn, range)?;
    let mut overview = OverviewDto::new(&shares, &entries);
    overview.days = days(conn, tz, range, hour)?;
    Ok(overview)
}

#[tauri::command]
pub async fn categories_overview(app: AppHandle, range: RangeArg) -> CmdResult<OverviewDto> {
    current(app, move |conn| {
        let hour = DAY_START_HOUR.read(conn)?;
        let tz = TimeZone::system();
        overview(conn, &tz, resolve_range(&range, &tz, hour)?, hour)
    })
    .await
}

/// Recorded apps and sites that hold `text`; with no text, those without a
/// category, over all time.
#[tauri::command]
pub async fn categories_search(app: AppHandle, text: String) -> CmdResult<Vec<EntryDto>> {
    current(app, move |conn| {
        let hits = categories::search(conn, &text, SEARCH_LIMIT)?;
        Ok(hits.iter().map(EntryDto::from).collect())
    })
    .await
}

#[tauri::command]
pub async fn categories_uncategorized(app: AppHandle) -> CmdResult<Vec<EntryDto>> {
    current(app, |conn| {
        let all = TimeRange {
            from_ms: 0,
            to_ms: i64::MAX,
        };
        let entries = categories::entries(conn, all)?;
        let without = entries
            .iter()
            .filter(|e| e.category.is_none() && !e.value.is_empty());
        Ok(without.map(EntryDto::from).collect())
    })
    .await
}

/// What `text` is, as typed into the test box: an app, an address or a title.
fn subject_of(text: &str, allow: &QueryAllowlist) -> Subject {
    let text = text.trim();
    let mut subject = Subject::default();
    if text.to_lowercase().ends_with(".exe") {
        subject.exe = text.to_lowercase();
        return subject;
    }
    let full = if text.contains("://") {
        text.to_owned()
    } else {
        format!("https://{text}")
    };
    let address = !text.contains(char::is_whitespace) && text.contains('.');
    match address.then(|| normalize(&full, allow)).flatten() {
        Some(Normalized { site, url }) => {
            subject.kind = AppKind::Browser;
            subject.host = (site != BROWSER_SITE).then_some(site);
            subject.url = url;
        }
        None => subject.title = text.to_owned(),
    }
    subject
}

/// The test box of the rules. It reads only the rules, never the history, so
/// it can't show a Hidden name.
fn test_rules(conn: &Connection, text: &str) -> CmdResult<RuleTestDto> {
    let subject = subject_of(text, &allow(conn)?);
    let outcome = Tree::load(conn)?.matcher().resolve(&subject);
    Ok(RuleTestDto::from(&outcome))
}

#[tauri::command]
pub async fn categories_test(app: AppHandle, text: String) -> CmdResult<RuleTestDto> {
    current(app, move |conn| test_rules(conn, &text)).await
}

#[cfg(test)]
mod tests {
    use tracker_categories::Productivity;

    use super::*;

    #[test]
    fn the_test_box_tells_apps_addresses_and_titles_apart() {
        let conn = tracker_store::open_in_memory().expect("db");
        let got = |text: &str| test_rules(&conn, text).expect("test");
        assert_eq!(got("Code.exe").category, Some(2));
        assert_eq!(got("www.youtube.com/watch?v=x").category, Some(7));
        let title = got("a plain title");
        assert_eq!(title.category, None);
        assert_eq!(title.productivity, Productivity::Neutral.level());
    }

    #[test]
    fn the_test_box_shows_nothing_hidden() {
        let conn = tracker_store::open_in_memory().expect("db");
        conn.execute_batch(
            "INSERT INTO apps (id, exe_name, first_seen_ms) VALUES (1, 'code.exe', 0); \
             INSERT INTO titles (id, text) VALUES (1, 'secret plan'); \
             INSERT INTO activities (id, app_id, title_id) VALUES (1, 1, 1); \
             INSERT INTO privacy_rules (id, match_type, pattern, level, created_ms) \
                 VALUES (1, 'app', 'code.exe', 'hidden', 0); \
             INSERT INTO hidden_activities (activity_id, rule_id) VALUES (1, 1);",
        )
        .expect("hidden");
        // It reads the rules only: what it returns holds ids, no names.
        let got = test_rules(&conn, "code.exe").expect("test");
        let shown = serde_json::to_string(&got).expect("json");
        assert!(
            !shown.contains("secret") && !shown.contains("code"),
            "{shown}"
        );
    }

    #[test]
    fn an_alias_takes_only_a_category_that_exists() {
        let conn = tracker_store::open_in_memory().expect("db");
        let alias = tracker_store::repo::alias_id(&conn, "Reading").expect("alias");
        set_alias_category(&conn, alias, Some(5)).expect("set");
        assert!(set_alias_category(&conn, alias, Some(99)).is_err());
        assert_eq!(page(&conn).expect("page").aliases[0].category, Some(5));
    }
}
