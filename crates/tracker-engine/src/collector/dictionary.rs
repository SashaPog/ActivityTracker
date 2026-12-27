//! Names → ids in the database (SPEC §5). Rows are written when a name is
//! first seen, since segments need their ids.

use tracker_base::draft::Names;
use tracker_base::model::{
    AddrHash, AliasId, AppId, Layer, SampleKey, SiteId, State, TitleId, UrlId,
};
use tracker_base::web::title::strip_counter;
use tracker_base::web::url::{Normalized, QueryAllowlist, normalize};
use tracker_store::repo::ActivityKey;
use tracker_store::{Result, SegmentStore};

use super::gate::{Cleared, Marks};

/// The stored form of cleared names; the default is the desktop.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Ids {
    pub app: Option<AppId>,
    pub title: Option<TitleId>,
    pub site: Option<SiteId>,
    pub url: Option<UrlId>,
    pub alias: Option<AliasId>,
    pub addr_hash: Option<AddrHash>,
    pub private: bool,
}

impl Ids {
    pub fn key(self, layer: Layer, state: State) -> SampleKey {
        SampleKey {
            layer,
            state,
            app_id: self.app,
            title_id: self.title,
            url_id: self.url,
            site_id: self.site,
            alias_id: self.alias,
            addr_hash: self.addr_hash,
            private: self.private,
            away_reason: None,
        }
    }
}

#[derive(Debug)]
struct Known {
    names: Names<'static>,
    marks: Marks,
    ids: Ids,
}

/// How many sources of a background layer are remembered.
const BESIDE_KNOWN: usize = 8;

/// Looks names up, and remembers the last ones of each layer: a steady window
/// costs a few compares per tick instead of database lookups.
///
/// It takes only what passed the gate:
///
/// ```
/// use tracker_base::{draft::Names, model::Layer};
/// use tracker_engine::collector::{dictionary::Dictionary, gate};
/// fn store(dictionary: &mut Dictionary, db: &mut rusqlite::Connection, names: Names<'_>) {
///     let _ = dictionary.ids(db, Layer::Main, Some(&gate::clear(names, &gate::Policy::default())), 0);
/// }
/// ```
///
/// Names straight from a draft don't compile:
///
/// ```compile_fail,E0308
/// use tracker_base::{draft::Names, model::Layer};
/// use tracker_engine::collector::{dictionary::Dictionary, gate};
/// fn store(dictionary: &mut Dictionary, db: &mut rusqlite::Connection, names: Names<'_>) {
///     let _ = dictionary.ids(db, Layer::Main, Some(&names), 0);
/// }
/// ```
#[derive(Debug, Default)]
pub struct Dictionary {
    /// Query keys kept per domain (SPEC §5.1).
    allowlist: QueryAllowlist,
    main: Vec<Known>,
    watch: Vec<Known>,
    audio: Vec<Known>,
}

impl Dictionary {
    /// `allowlist`: the `url.query_allowlist` setting over the defaults.
    pub fn new(allowlist: QueryAllowlist) -> Self {
        Self {
            allowlist,
            ..Self::default()
        }
    }

    /// The ids of `cleared`, which is what `layer` records at `now_ms`.
    /// `None`, the desktop, has none.
    pub fn ids(
        &mut self,
        store: &mut impl SegmentStore,
        layer: Layer,
        cleared: Option<&Cleared<'_>>,
        now_ms: i64,
    ) -> Result<Ids> {
        let Some(cleared) = cleared else {
            return Ok(Ids::default());
        };
        let (names, marks) = (cleared.names(), cleared.marks());
        let known = match layer {
            Layer::Main => (&mut self.main, 1),
            Layer::BgWatch => (&mut self.watch, BESIDE_KNOWN),
            Layer::BgAudio => (&mut self.audio, BESIDE_KNOWN),
        };
        let (known, room) = known;
        let same = |k: &&Known| k.names == *names && k.marks == marks;
        if let Some(found) = known.iter().find(same) {
            return Ok(found.ids);
        }
        let ids = look_up(store, &self.allowlist, names, marks, now_ms)?;
        if known.len() >= room {
            known.remove(0);
        }
        known.push(Known {
            names: names.to_owned(),
            marks,
            ids,
        });
        Ok(ids)
    }
}

fn look_up(
    store: &mut impl SegmentStore,
    allowlist: &QueryAllowlist,
    names: &Names<'_>,
    marks: Marks,
    now_ms: i64,
) -> Result<Ids> {
    let description = names.description.as_deref();
    let app = if marks.app_kept {
        Some(store.app_id(&names.exe_name, &names.exe_path, description, now_ms)?)
    } else {
        None
    };
    // "(170) Song - YouTube" is stored as "Song - YouTube" (task 4.10.3).
    let title = match names.url {
        Some(_) => strip_counter(&names.title),
        None => &names.title,
    };
    let title = match title {
        "" => None,
        title => Some(store.title_id(title)?),
    };
    // A URL that does not parse keeps only the title.
    let page = names.url.as_deref().and_then(|u| normalize(u, allowlist));
    let (site, url) = match page {
        Some(Normalized { site, url }) => {
            let (site, url) = store.url_ids(&site, url.as_deref())?;
            if let (Some(url), Some(genre)) = (url, names.genre.as_deref()) {
                store.url_genre(url, genre)?;
            }
            (Some(site), url)
        }
        None => (None, None),
    };
    if let (Some(app), Some(rule)) = (app, marks.hidden) {
        let key = ActivityKey {
            app,
            site,
            url,
            title,
        };
        store.mark_hidden(key, rule)?;
    }
    Ok(Ids {
        app,
        title,
        site,
        url,
        alias: marks.alias.map(|a| a.id),
        addr_hash: marks.alias.and_then(|a| a.hash),
        private: marks.private,
    })
}
