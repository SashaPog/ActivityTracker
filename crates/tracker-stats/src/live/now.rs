//! What is in front now, privacy-filtered.

use rusqlite::{Connection, OptionalExtension};
use tracker_base::live::LiveSnapshot;
use tracker_base::model::{AwayReason, Layer, SampleKey, State};
use tracker_store::Result;

use super::LiveSplit;
use super::names::Names;
use crate::counted::{Block, is_used};
use crate::top::TopKey;

/// What the "Now" bar names, privacy-filtered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NowLabel {
    App(String),
    Alias(String),
    Private,
    Desktop,
    Away(AwayReason),
}

/// Something that plays beside the window in front (DS.2.2), privacy-filtered
/// as the front is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NowPlaying {
    /// A video that can be seen (`bg_watch`), else sound only.
    pub watched: bool,
    pub label: NowLabel,
    /// A browser's tab: its registrable domain.
    pub site: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveNow {
    pub label: NowLabel,
    /// With a browser in front under its own name: the tab's registrable
    /// domain (task 4.6.1). Never for alias, private or browser pages.
    pub site: Option<String>,
    pub state: State,
    pub since_ms: i64,
    pub pending_since_ms: Option<i64>,
    /// The dashboard row in front (task 4.10.4): its block and its key as
    /// the UI keys top entries (`app:3`, `alias:2`, `private`,
    /// `site:youtube.com`, `no_site`). Ids and domains only. `None` for
    /// desktop and away.
    pub row: Option<(Block, String)>,
    /// The page in front (its normalized URL), only when pages are asked
    /// for (Detailed) and never for alias or private time.
    pub page: Option<String>,
    /// What plays in the background, the watched one first.
    pub playing: Vec<NowPlaying>,
}

fn now_label(conn: &Connection, key: &SampleKey) -> Result<NowLabel> {
    if let Some(reason) = key.away_reason.filter(|_| key.state == State::Away) {
        return Ok(NowLabel::Away(reason));
    }
    if key.private {
        return Ok(NowLabel::Private);
    }
    if let Some(alias) = key.alias_id {
        let name: Option<String> = conn
            .query_row("SELECT name FROM aliases WHERE id = ?1", [alias.0], |r| {
                r.get(0)
            })
            .optional()?;
        // An alias never falls back to the app behind it.
        return Ok(NowLabel::Alias(name.unwrap_or_default()));
    }
    let Some(app) = key.app_id else {
        return Ok(NowLabel::Desktop);
    };
    let name: Option<String> = conn
        .query_row(
            "SELECT coalesce(display_name, exe_name) FROM apps WHERE id = ?1",
            [app.0],
            |r| r.get(0),
        )
        .optional()?;
    Ok(NowLabel::App(name.unwrap_or_default()))
}

/// The registrable domain of the key's site, if it has a real one.
fn now_site(conn: &Connection, key: &SampleKey) -> Result<Option<String>> {
    if key.private || key.alias_id.is_some() {
        return Ok(None);
    }
    let Some(site) = key.site_id else {
        return Ok(None);
    };
    let domain: Option<String> = conn
        .query_row("SELECT domain FROM sites WHERE id = ?1", [site.0], |r| {
            r.get(0)
        })
        .optional()?;
    Ok(domain
        .filter(|d| d != tracker_base::web::url::BROWSER_SITE)
        .map(|d| tracker_base::web::psl::registrable_domain(&d).to_owned()))
}

/// The dashboard row of the key in front (task 4.10.4), keyed as the UI
/// keys top entries; `None` for desktop and away.
fn now_row(names: &mut Names<'_>, key: &SampleKey) -> Result<Option<(Block, String)>> {
    if !is_used(key) {
        return Ok(None);
    }
    let block = names.block(key)?;
    Ok(top_key(names, key, block)?.map(|k| (block, k.id())))
}

/// The top entry the used time of `key` belongs to in `block`, as `used()`
/// groups the stored time.
pub(super) fn top_key(
    names: &mut Names<'_>,
    key: &SampleKey,
    block: Block,
) -> Result<Option<TopKey>> {
    Ok(if key.private {
        Some(TopKey::Private)
    } else if let Some(alias) = key.alias_id {
        Some(TopKey::Alias(alias))
    } else if block == Block::Browser {
        Some(match key.site_id {
            Some(site) => names.domain(site.0)?.map_or(TopKey::NoSite, TopKey::Site),
            None => TopKey::NoSite,
        })
    } else {
        key.app_id.map(TopKey::App)
    })
}

/// The page in front: its URL, if it has a site's row and pages are asked for.
fn now_page(
    names: &mut Names<'_>,
    key: &SampleKey,
    row: Option<&(Block, String)>,
    split: LiveSplit,
) -> Result<Option<String>> {
    match (row, key.url_id) {
        (Some((Block::Browser, id)), Some(url))
            if split == LiveSplit::Pages && id.starts_with("site:") =>
        {
            names.url(url.0)
        }
        _ => Ok(None),
    }
}

fn now_playing(conn: &Connection, key: &SampleKey) -> Result<NowPlaying> {
    let label = now_label(conn, key)?;
    let site = match label {
        NowLabel::App(_) => now_site(conn, key)?,
        _ => None,
    };
    Ok(NowPlaying {
        watched: key.layer == Layer::BgWatch,
        label,
        site,
    })
}

/// Every source that plays; two tabs of one site are named once.
fn all_playing(conn: &Connection, keys: &[SampleKey]) -> Result<Vec<NowPlaying>> {
    let mut found = Vec::new();
    for key in keys {
        let playing = now_playing(conn, key)?;
        if !found.contains(&playing) {
            found.push(playing);
        }
    }
    Ok(found)
}

pub(super) fn live_now(
    names: &mut Names<'_>,
    snap: &LiveSnapshot,
    split: LiveSplit,
) -> Result<Option<LiveNow>> {
    let Some(front) = snap.current else {
        return Ok(None);
    };
    let label = now_label(names.conn, &front.key)?;
    let site = match label {
        NowLabel::App(_) => now_site(names.conn, &front.key)?,
        _ => None,
    };
    let row = now_row(names, &front.key)?;
    let page = now_page(names, &front.key, row.as_ref(), split)?;
    Ok(Some(LiveNow {
        label,
        site,
        state: front.key.state,
        since_ms: front.since_ms,
        pending_since_ms: snap.pending_since_ms,
        row,
        page,
        playing: all_playing(names.conn, &snap.playing)?,
    }))
}
