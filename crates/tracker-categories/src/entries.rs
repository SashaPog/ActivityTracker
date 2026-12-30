//! What the categories hold (SPEC §9.5): each app or site with its time, its
//! pages or titles, and the rule that put it there. The overview, the
//! Uncategorized list and the search in the history read this.
//!
//! Names are as they may be shown: a Hidden activity under its cover, unless
//! the caller revealed them.

use std::collections::HashMap;

use rusqlite::{Connection, Row};
use tracker_base::model::{CategoryId, Layer};
use tracker_base::web::url::BROWSER_SITE;
use tracker_stats::counted::NAMED;
use tracker_stats::{TimeRange, counted};
use tracker_store::Result;

use crate::model::Productivity;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum EntryKind {
    App,
    Site,
    Alias,
    Private,
}

/// A window title of an app, or a page of a site.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    pub title: String,
    pub url: Option<String>,
    pub ms: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub kind: EntryKind,
    pub category: Option<CategoryId>,
    pub name: String,
    /// What a rule for it looks for: the exe or the domain; empty for alias
    /// and private time.
    pub value: String,
    pub ms: i64,
    /// Its time at each productivity level, in the order of
    /// [`Productivity::ALL`]; all zero for private time.
    pub level_ms: [i64; 5],
    /// An app of the kind "game".
    pub game: bool,
    /// The rules that put its activities here, by id; none for alias time.
    pub rules: Vec<i64>,
    /// The most time first.
    pub pages: Vec<Page>,
}

/// An app or site that a search found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hit {
    pub entry: Entry,
    /// The title or address of its page that holds the text, if its own name
    /// does not.
    pub found_in: Option<String>,
}

/// One group of rows of the query.
struct Found {
    entry: (Option<CategoryId>, EntryKind, String),
    name: String,
    rule: Option<i64>,
    page: Option<(String, Option<String>)>,
    ms: i64,
    game: bool,
    level: Productivity,
}

fn read(r: &Row<'_>) -> rusqlite::Result<Found> {
    let exe: Option<String> = r.get(0)?;
    let display: Option<String> = r.get(1)?;
    let browser: bool = r.get(2)?;
    let site: Option<String> = r.get(3)?;
    let url: Option<String> = r.get(4)?;
    let title: Option<String> = r.get(5)?;
    let alias: Option<String> = r.get(6)?;
    let private: bool = r.get(7)?;
    let category = r.get::<_, Option<i64>>(8)?.map(CategoryId);
    let site = site.filter(|s| browser && s != BROWSER_SITE);
    let (kind, name, value) = match (private, alias, site, exe) {
        (true, ..) => (EntryKind::Private, "Private time".to_owned(), String::new()),
        (false, Some(alias), ..) => (EntryKind::Alias, alias, String::new()),
        (false, None, Some(site), _) => (EntryKind::Site, site.clone(), site),
        (false, None, None, exe) => {
            let exe = exe.unwrap_or_default();
            let name = display.unwrap_or_else(|| exe.clone());
            (EntryKind::App, name, exe)
        }
    };
    let named = matches!(kind, EntryKind::App | EntryKind::Site);
    let page = named && (url.is_some() || title.is_some());
    Ok(Found {
        entry: (category, kind, if named { value } else { name.clone() }),
        name,
        rule: r.get::<_, Option<i64>>(9)?.filter(|_| named),
        page: page.then(|| (title.unwrap_or_default(), url)),
        ms: r.get::<_, Option<i64>>(10)?.unwrap_or(0),
        game: matches!(kind, EntryKind::App) && r.get(11)?,
        level: r
            .get::<_, Option<i64>>(12)?
            .and_then(Productivity::from_level)
            .unwrap_or_default(),
    })
}

fn found(conn: &Connection, range: TimeRange) -> Result<Vec<Found>> {
    let sql = format!(
        "WITH {} \
         SELECT a.exe_name, a.display_name, ifnull(a.kind = 'browser', 0), s.domain, u.url, \
                t.text, al.name, c.private, \
                CASE WHEN c.activity_id IS NULL THEN own.category_id \
                     ELSE ac.category_id END AS resolved, \
                ac.rule_id, sum(c.dur), ifnull(a.kind = 'game', 0), \
                CASE WHEN c.activity_id IS NULL THEN oc.default_productivity \
                     ELSE ac.productivity END AS level \
         FROM counted c {NAMED} \
         LEFT JOIN aliases own ON own.id = c.stored_alias_id \
         LEFT JOIN activity_categories ac ON ac.activity_id = c.activity_id \
         LEFT JOIN categories oc ON oc.id = own.category_id \
         WHERE c.state != 'away' AND NOT c.nobody \
         GROUP BY c.app_id, c.site_id, c.url_id, c.title_id, c.alias_id, c.private, \
                  resolved, ac.rule_id, level",
        counted(Layer::Main)
    );
    let rows = conn
        .prepare_cached(&sql)?
        .query_map([range.from_ms, range.to_ms], read)?
        .collect::<rusqlite::Result<_>>()?;
    Ok(rows)
}

fn add_page(pages: &mut Vec<Page>, title: String, url: Option<String>, ms: i64) {
    // A page is one row whatever its title was; a title without a page too.
    let same = |p: &&mut Page| match &url {
        Some(_) => p.url == url,
        None => p.url.is_none() && p.title == title,
    };
    match pages.iter_mut().find(same) {
        Some(page) => page.ms += ms,
        None => pages.push(Page { title, url, ms }),
    }
}

/// Adds one group of rows to its app or site.
fn add(
    entry: &mut Entry,
    ms: i64,
    level: Productivity,
    rule: Option<i64>,
    page: Option<(String, Option<String>)>,
) {
    entry.ms += ms;
    let private = entry.kind == EntryKind::Private;
    if let Some(at) = entry.level_ms.get_mut(level as usize).filter(|_| !private) {
        *at += ms;
    }
    if let Some(rule) = rule.filter(|r| !entry.rules.contains(r)) {
        entry.rules.push(rule);
    }
    if let Some((title, url)) = page {
        add_page(&mut entry.pages, title, url, ms);
    }
}

/// The used time of the `main` layer in `range` by category and app or site,
/// the most time first.
pub fn entries(conn: &Connection, range: TimeRange) -> Result<Vec<Entry>> {
    let mut by_key: HashMap<_, Entry> = HashMap::new();
    for f in found(conn, range)?.into_iter().filter(|f| f.ms > 0) {
        let (category, kind, value) = f.entry.clone();
        let entry = by_key.entry(f.entry).or_insert_with(|| Entry {
            kind,
            category,
            name: f.name,
            value: match kind {
                EntryKind::App | EntryKind::Site => value,
                EntryKind::Alias | EntryKind::Private => String::new(),
            },
            ms: 0,
            level_ms: [0; 5],
            game: f.game,
            rules: Vec::new(),
            pages: Vec::new(),
        });
        add(entry, f.ms, f.level, f.rule, f.page);
    }
    let mut entries: Vec<Entry> = by_key.into_values().collect();
    for entry in &mut entries {
        entry.rules.sort_unstable();
        entry
            .pages
            .sort_by(|a, b| b.ms.cmp(&a.ms).then_with(|| a.title.cmp(&b.title)));
    }
    entries.sort_by(|a, b| b.ms.cmp(&a.ms).then_with(|| a.name.cmp(&b.name)));
    Ok(entries)
}

/// Apps and sites whose name, address or page titles hold `text`, over all
/// time, at most `limit`: first those named so, then those with such a page,
/// which then leads their pages. Hidden ones are not found by their names.
pub fn search(conn: &Connection, text: &str, limit: usize) -> Result<Vec<Hit>> {
    let needle = text.trim().to_lowercase();
    if needle.is_empty() {
        return Ok(Vec::new());
    }
    let holds = |s: &str| s.to_lowercase().contains(&needle);
    let held = |p: &Page| {
        let title = Some(&p.title).filter(|t| holds(t));
        title.or(p.url.as_ref().filter(|u| holds(u))).cloned()
    };
    let all = TimeRange {
        from_ms: 0,
        to_ms: i64::MAX,
    };
    let (named, others): (Vec<_>, Vec<_>) = entries(conn, all)?
        .into_iter()
        .filter(|e| matches!(e.kind, EntryKind::App | EntryKind::Site))
        .partition(|e| holds(&e.name) || holds(&e.value));
    let named = named.into_iter().map(|entry| Hit {
        entry,
        found_in: None,
    });
    let by_page = others.into_iter().filter_map(|entry| {
        let found_in = Some(entry.pages.iter().find_map(held)?);
        Some(Hit { entry, found_in })
    });
    let mut hits: Vec<Hit> = named.chain(by_page).take(limit).collect();
    for hit in &mut hits {
        hit.entry.pages.sort_by_cached_key(|p| held(p).is_none());
    }
    Ok(hits)
}

#[cfg(test)]
mod tests;
