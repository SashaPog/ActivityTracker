//! Settings → Passive and Background (task 7.12.4): what was seen lately, the
//! block and the allow list of each part, and which of them works.

use jiff::Timestamp;
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use tauri::AppHandle;
use tracker_base::model::{AppId, AppKind, CountList, CountPart, SiteId};
use tracker_base::privacy::{MatchType, Rule, Subject};
use tracker_base::web::url::{QueryAllowlist, normalize};
use tracker_stats::{How, TimeRange};
use tracker_store::{AppInfo, Listed};

use super::{CmdResult, CommandError, change, query};
use crate::lock;

/// "Lately": the time the lists are chosen from.
const SEEN_OVER_MS: i64 = 7 * 24 * 3_600_000;

/// `passive` or `background`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "CountPart"))]
#[serde(rename_all = "snake_case")]
pub enum PartArg {
    Passive,
    Background,
}

impl From<PartArg> for CountPart {
    fn from(p: PartArg) -> Self {
        match p {
            PartArg::Passive => CountPart::Passive,
            PartArg::Background => CountPart::Background,
        }
    }
}

/// `block` or `allow`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "CountList"))]
#[serde(rename_all = "snake_case")]
pub enum ListArg {
    Block,
    Allow,
}

impl From<ListArg> for CountList {
    fn from(l: ListArg) -> Self {
        match l {
            ListArg::Block => CountList::Block,
            ListArg::Allow => CountList::Allow,
        }
    }
}

impl From<CountList> for ListArg {
    fn from(l: CountList) -> Self {
        match l {
            CountList::Block => ListArg::Block,
            CountList::Allow => ListArg::Allow,
        }
    }
}

/// Which block of the page a thing is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "CountKind"))]
#[serde(rename_all = "snake_case")]
pub enum KindDto {
    App,
    Site,
    Game,
}

/// An app or a site, as the lists name it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "CountEntry"))]
pub struct EntryDto {
    pub kind: KindDto,
    pub id: i64,
    pub name: String,
}

/// What a thing's passive time was mostly for, or where its background time
/// mostly was.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "CountHow"))]
#[serde(rename_all = "snake_case")]
pub enum HowDto {
    Mic,
    Video,
    Sound,
    Fullscreen,
    OnScreen,
    SoundOnly,
}

impl From<How> for HowDto {
    fn from(h: How) -> Self {
        match h {
            How::Mic => HowDto::Mic,
            How::Video => HowDto::Video,
            How::Sound => HowDto::Sound,
            How::Fullscreen => HowDto::Fullscreen,
            How::OnScreen => HowDto::OnScreen,
            How::SoundOnly => HowDto::SoundOnly,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "CountSeen"))]
pub struct SeenDto {
    pub entry: EntryDto,
    pub how: HowDto,
    pub ms: i64,
}

/// One part's page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "Counts"))]
pub struct CountsDto {
    /// The list that works; `null`: everything goes by the rules.
    pub working: Option<ListArg>,
    /// The background lists that also hide past time.
    pub hides_past: Vec<ListArg>,
    pub block: Vec<EntryDto>,
    pub allow: Vec<EntryDto>,
    /// Of the last 7 days, the longest first.
    pub seen: Vec<SeenDto>,
    /// The names of the apps that can be added by typing.
    pub apps: Vec<String>,
}

/// One thing put into a list, or taken out of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "CountListed"))]
pub struct ListedArg {
    pub part: PartArg,
    pub list: ListArg,
    /// A site, or else an app.
    pub site: bool,
    pub id: i64,
    /// Put in, or taken out.
    pub listed: bool,
}

/// The apps and sites as they may be shown: while the app is locked, not
/// those a privacy rule names (SPEC §6.5).
struct Names {
    apps: Vec<AppInfo>,
    rules: Vec<Rule>,
}

impl Names {
    fn read(conn: &Connection, now_ms: i64, all: bool) -> CmdResult<Self> {
        let since = now_ms.saturating_sub(SEEN_OVER_MS);
        let rules = if all {
            Vec::new()
        } else {
            tracker_store::repo::privacy_rules(conn)?
                .iter()
                .cloned()
                .collect()
        };
        let mut apps = tracker_store::list_apps(conn, since)?;
        let ruled = |exe: &str| {
            rules
                .iter()
                .any(|r| r.match_type == MatchType::App && r.pattern == exe)
        };
        apps.retain(|a| !ruled(&a.exe_name));
        Ok(Self { apps, rules })
    }

    fn app(&self, id: AppId) -> Option<EntryDto> {
        let app = self.apps.iter().find(|a| a.id == id)?;
        Some(EntryDto {
            kind: if app.kind == AppKind::Game {
                KindDto::Game
            } else {
                KindDto::App
            },
            id: id.0,
            name: name_of(app),
        })
    }

    fn site(&self, conn: &Connection, id: SiteId) -> CmdResult<Option<EntryDto>> {
        let domain = tracker_store::site_domain(conn, id)?;
        let subject = Subject {
            host: Some(domain.clone()),
            ..Subject::default()
        };
        let ruled = self
            .rules
            .iter()
            .any(|r| r.match_type == MatchType::Domain && r.matches(&subject));
        Ok((!ruled).then_some(EntryDto {
            kind: KindDto::Site,
            id: id.0,
            name: domain,
        }))
    }

    fn entry(&self, conn: &Connection, listed: Listed) -> CmdResult<Option<EntryDto>> {
        match listed {
            Listed::App(id) => Ok(self.app(id)),
            Listed::Site(id) => self.site(conn, id),
        }
    }
}

fn name_of(app: &AppInfo) -> String {
    app.display_name
        .clone()
        .unwrap_or_else(|| app.exe_name.clone())
}

fn entries(
    conn: &Connection,
    names: &Names,
    part: CountPart,
    list: CountList,
) -> CmdResult<Vec<EntryDto>> {
    let mut out = Vec::new();
    for listed in tracker_store::listed(conn, part, list)? {
        out.extend(names.entry(conn, listed)?);
    }
    Ok(out)
}

fn seen_entries(
    conn: &Connection,
    names: &Names,
    part: CountPart,
    now_ms: i64,
) -> CmdResult<Vec<SeenDto>> {
    let range = TimeRange {
        from_ms: now_ms.saturating_sub(SEEN_OVER_MS),
        to_ms: now_ms,
    };
    let mut out = Vec::new();
    for seen in tracker_stats::seen(conn, range, part)? {
        let listed = if seen.site {
            Listed::Site(SiteId(seen.id))
        } else {
            Listed::App(AppId(seen.id))
        };
        if let Some(entry) = names.entry(conn, listed)? {
            out.push(SeenDto {
                entry,
                how: seen.how.into(),
                ms: seen.ms,
            });
        }
    }
    Ok(out)
}

fn hiding(conn: &Connection, part: CountPart) -> CmdResult<Vec<ListArg>> {
    let mut out = Vec::new();
    for list in [CountList::Block, CountList::Allow] {
        if part == CountPart::Background && tracker_store::hides_past(conn, list)? {
            out.push(list.into());
        }
    }
    Ok(out)
}

fn counts_in(conn: &Connection, part: CountPart, now_ms: i64, all: bool) -> CmdResult<CountsDto> {
    let names = Names::read(conn, now_ms, all)?;
    Ok(CountsDto {
        working: tracker_store::working_list(conn, part)?.map(Into::into),
        hides_past: hiding(conn, part)?,
        block: entries(conn, &names, part, CountList::Block)?,
        allow: entries(conn, &names, part, CountList::Allow)?,
        seen: seen_entries(conn, &names, part, now_ms)?,
        apps: names.apps.iter().map(name_of).collect(),
    })
}

/// What a typed name means: an app by its name or exe, else a site by its
/// domain.
fn typed(conn: &Connection, name: &str, now_ms: i64) -> CmdResult<Listed> {
    let wanted = name.trim().to_lowercase();
    let apps = tracker_store::list_apps(conn, now_ms)?;
    let app = apps
        .iter()
        .find(|a| name_of(a).to_lowercase() == wanted || a.exe_name.to_lowercase() == wanted);
    if let Some(app) = app {
        return Ok(Listed::App(app.id));
    }
    let domain = (wanted.contains('.') && !wanted.contains(char::is_whitespace))
        .then(|| format!("https://{wanted}"))
        .and_then(|url| normalize(&url, &QueryAllowlist::default()))
        .ok_or_else(|| {
            CommandError::InvalidArgument("no app has this name, and it is no site".into())
        })?;
    let site = tracker_store::upsert_site(conn, &domain.site)?;
    Ok(Listed::Site(site))
}

#[tauri::command]
pub async fn counts_get(app: AppHandle, part: PartArg) -> CmdResult<CountsDto> {
    let handle = app.clone();
    query(app, move |conn| {
        let all = lock::allowed(&handle, conn)?;
        counts_in(conn, part.into(), Timestamp::now().as_millisecond(), all)
    })
    .await
}

/// Turns a list on, and the other off; `null` turns both off.
#[tauri::command]
pub async fn counts_turn(app: AppHandle, part: PartArg, list: Option<ListArg>) -> CmdResult<()> {
    change(app, move |conn| {
        let list = list.map(Into::into);
        Ok(tracker_store::set_working_list(conn, part.into(), list)?)
    })
    .await
}

/// Whether a background list also hides the past time it keeps out.
#[tauri::command]
pub async fn counts_hide_past(app: AppHandle, list: ListArg, on: bool) -> CmdResult<()> {
    change(app, move |conn| {
        Ok(tracker_store::set_hides_past(conn, list.into(), on)?)
    })
    .await
}

/// Puts an app or a site into a list, or takes it out.
#[tauri::command]
pub async fn counts_change(app: AppHandle, change_of: ListedArg) -> CmdResult<()> {
    change(app, move |conn| {
        let entry = if change_of.site {
            Listed::Site(SiteId(change_of.id))
        } else {
            Listed::App(AppId(change_of.id))
        };
        let (part, list) = (change_of.part.into(), change_of.list.into());
        if change_of.listed {
            tracker_store::add_listed(conn, part, list, entry)?;
        } else {
            tracker_store::remove_listed(conn, part, list, entry)?;
        }
        Ok(())
    })
    .await
}

/// Puts what was typed into a list: an app's name, or a site's domain.
#[tauri::command]
pub async fn counts_add(
    app: AppHandle,
    part: PartArg,
    list: ListArg,
    name: String,
) -> CmdResult<()> {
    change(app, move |conn| {
        let entry = typed(conn, &name, Timestamp::now().as_millisecond())?;
        Ok(tracker_store::add_listed(
            conn,
            part.into(),
            list.into(),
            entry,
        )?)
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_typed_name_is_an_app_or_a_site_and_the_lock_hides_ruled_ones() {
        let conn = tracker_store::open_in_memory().expect("db");
        let player = tracker_store::upsert_app(&conn, "player.exe", None, 0).expect("app");
        let part = CountPart::Passive;
        for name in ["Player.exe", "https://www.Example.com/page"] {
            let entry = typed(&conn, name.trim_start_matches("https://"), 0).expect("typed");
            tracker_store::add_listed(&conn, part, CountList::Block, entry).expect("add");
        }
        assert!(typed(&conn, "no such app", 0).is_err());

        let block = counts_in(&conn, part, 1_000, true).expect("counts").block;
        let named: Vec<_> = block.iter().map(|e| (e.kind, e.name.as_str())).collect();
        assert_eq!(
            named,
            [(KindDto::App, "player.exe"), (KindDto::Site, "example.com")]
        );
        assert_eq!(block[0].id, player.0);

        conn.execute(
            "INSERT INTO privacy_rules (match_type, pattern, level, created_ms) \
             VALUES ('domain', 'example.com', 'hidden', 0)",
            [],
        )
        .expect("rule");
        let locked = counts_in(&conn, part, 1_000, false).expect("counts");
        assert_eq!(locked.block.len(), 1);
    }
}
