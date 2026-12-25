//! Live time per row of the block lists (tasks 4.10 and F.1.1): the top
//! entries, and below them the pages and window titles, keyed as the stored
//! lists key theirs, so the UI can add one to the other. Without it a row
//! that shows stored time only loses seconds whenever the settled point moves
//! back to the start of the pending time (task F.1.4).

use tracker_base::live::LivePiece;
use tracker_base::model::{SampleKey, State};
use tracker_base::web::title::strip_counter;
use tracker_store::Result;

use super::names::Names;
use super::now::top_key;
use super::{LiveDay, LiveSplit, PieceCtx};
use crate::counted::Block;
use crate::top::TopKey;

/// Live time of one top entry of a block.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct LiveRow {
    pub block: Block,
    /// As the UI keys top entries (`TopKey::id`).
    pub key: String,
    /// Used time, pending included.
    pub used_ms: i64,
    /// The parts of it: tentative time counts as active here, as long as it
    /// is tentative, so that a game's "played" doesn't step back.
    pub active_ms: i64,
    pub afk_ms: i64,
    /// The row in front: it ticks.
    pub current: bool,
}

/// Live used time of one page or window title below a top entry.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct LiveChild {
    pub block: Block,
    /// The top entry it belongs to.
    pub parent: String,
    /// A site's page: its normalized URL.
    pub url: Option<String>,
    /// Without a URL: the window title, as the list shows it.
    pub title: Option<String>,
    pub used_ms: i64,
}

/// Adds `ms` of the used time of `piece` to its rows.
pub(super) fn add(
    day: &mut LiveDay,
    names: &mut Names<'_>,
    ctx: &PieceCtx<'_>,
    (piece, block, ms): (&LivePiece, Block, i64),
) -> Result<()> {
    let Some(top) = top_key(names, &piece.key, block)? else {
        return Ok(());
    };
    let id = top.id();
    let front = match ctx.current {
        Some(key) => {
            let front_block = names.block(key)?;
            top_key(names, key, front_block)?.filter(|_| front_block == block)
        }
        None => None,
    };
    let is = |state| !piece.pending && piece.key.state == state;
    let active = piece.pending || piece.key.state == State::Active;
    add_row(
        &mut day.rows,
        LiveRow {
            block,
            current: front.as_ref() == Some(&top),
            key: id.clone(),
            used_ms: ms,
            active_ms: if active { ms } else { 0 },
            afk_ms: if is(State::Afk) { ms } else { 0 },
        },
    );
    // Nothing is stored below alias and private time (SPEC §6.3).
    if ctx.split == LiveSplit::Pages && !matches!(top, TopKey::Alias(_) | TopKey::Private) {
        let (url, title) = below(names, &piece.key, &top, block)?;
        add_child(
            &mut day.children,
            LiveChild {
                block,
                parent: id,
                url,
                title,
                used_ms: ms,
            },
        );
    }
    Ok(())
}

/// What names the row below `top`: a site's page by its URL, else the title.
fn below(
    names: &mut Names<'_>,
    key: &SampleKey,
    top: &TopKey,
    block: Block,
) -> Result<(Option<String>, Option<String>)> {
    if matches!(top, TopKey::Site(_))
        && let Some(url) = key.url_id
    {
        return Ok((names.url(url.0)?, None));
    }
    let title = match key.title_id {
        Some(id) => names.title(id.0)?,
        None => None,
    };
    let shown = |t: String| match block {
        Block::Browser => strip_counter(&t).to_owned(),
        Block::Games | Block::Apps => t,
    };
    Ok((None, title.map(shown)))
}

fn add_row(rows: &mut Vec<LiveRow>, new: LiveRow) {
    match rows
        .iter_mut()
        .find(|r| r.block == new.block && r.key == new.key)
    {
        Some(r) => {
            r.used_ms += new.used_ms;
            r.active_ms += new.active_ms;
            r.afk_ms += new.afk_ms;
        }
        None => rows.push(new),
    }
}

fn add_child(rows: &mut Vec<LiveChild>, new: LiveChild) {
    let same = |r: &&mut LiveChild| {
        r.block == new.block && r.parent == new.parent && r.url == new.url && r.title == new.title
    };
    match rows.iter_mut().find(same) {
        Some(r) => r.used_ms += new.used_ms,
        None => rows.push(new),
    }
}
