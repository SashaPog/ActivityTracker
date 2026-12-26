//! The content of one widget: the fields its items on have filled in
//! (task R.18.1). One shape for every widget; a field no item of it fills
//! stays `None`. Durations only, formatted by the UI.

use tracker_base::model::State;
use tracker_stats::{NowLabel, Today};

use super::{AppLine, CategoryBar, OverlayData};

/// What a widget shows. `None` is an item turned off or one that does not
/// apply (no session on Desktop or Away).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Content {
    pub label: Option<NowLabel>,
    pub site: Option<String>,
    pub state: Option<State>,
    pub session_ms: Option<i64>,
    /// AFK time of the same app in the session.
    pub session_afk_ms: Option<i64>,
    /// Today's state bar.
    pub bar: Option<Today>,
    /// Today's used and AFK time (all apps).
    pub used_ms: Option<i64>,
    pub afk_ms: Option<i64>,
    pub blocks: BlockContent,
    pub app_line: Option<AppLine>,
    pub categories: Option<Vec<CategoryBar>>,
}

/// Today's used time of each block.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BlockContent {
    pub browser_ms: Option<i64>,
    pub games_ms: Option<i64>,
    pub apps_ms: Option<i64>,
}

/// What an item does: puts its data in the content.
pub type Fill = fn(&mut Content, &OverlayData);

/// The app in front (name, site, state).
pub fn who(c: &mut Content, d: &OverlayData) {
    if let Some(f) = &d.front {
        c.label = Some(f.label.clone());
        c.site.clone_from(&f.site);
        c.state = Some(f.state);
    }
}

pub fn session(c: &mut Content, d: &OverlayData) {
    c.session_ms = d.front.as_ref().and_then(|f| f.session_ms);
}

pub fn session_afk(c: &mut Content, d: &OverlayData) {
    c.session_afk_ms = d.front.as_ref().and_then(|f| f.session_afk_ms);
}

pub fn who_and_session(c: &mut Content, d: &OverlayData) {
    who(c, d);
    session(c, d);
}

pub fn bar(c: &mut Content, d: &OverlayData) {
    c.bar = Some(d.today);
}

pub fn today_used(c: &mut Content, d: &OverlayData) {
    c.used_ms = Some(d.today.used_ms());
}

pub fn today(c: &mut Content, d: &OverlayData) {
    today_used(c, d);
    c.afk_ms = Some(d.today.afk_ms);
}

pub fn app_today(c: &mut Content, d: &OverlayData) {
    c.app_line.clone_from(&d.app_line);
}

pub fn browser(c: &mut Content, d: &OverlayData) {
    c.blocks.browser_ms = Some(d.blocks.browser_ms);
}

pub fn games(c: &mut Content, d: &OverlayData) {
    c.blocks.games_ms = Some(d.blocks.games_ms);
}

pub fn apps(c: &mut Content, d: &OverlayData) {
    c.blocks.apps_ms = Some(d.blocks.apps_ms);
}

pub fn categories(c: &mut Content, d: &OverlayData) {
    c.categories = Some(d.categories.clone());
}
