//! Names of ids in the live time.

use std::collections::HashMap;

use rusqlite::{Connection, OptionalExtension};
use tracker_base::model::{AliasId, AppId, SampleKey, SiteId};
use tracker_store::Result;

use crate::counted::{Block, block_of};
use crate::timeline::{Owner, owner_of};

/// What of a key says whose it is.
type OwnerKey = (Option<AppId>, Option<SiteId>, Option<AliasId>, bool);

/// Blocks of apps, site domains and URLs, looked up once per id per overlay.
pub(super) struct Names<'c> {
    pub(super) conn: &'c Connection,
    blocks: HashMap<Option<AppId>, Block>,
    domains: HashMap<i64, Option<String>>,
    urls: HashMap<i64, Option<String>>,
    titles: HashMap<i64, Option<String>>,
    owners: HashMap<OwnerKey, Owner>,
}

impl<'c> Names<'c> {
    pub(super) fn new(conn: &'c Connection) -> Self {
        Self {
            conn,
            blocks: HashMap::new(),
            domains: HashMap::new(),
            urls: HashMap::new(),
            titles: HashMap::new(),
            owners: HashMap::new(),
        }
    }

    pub(super) fn block(&mut self, key: &SampleKey) -> Result<Block> {
        if let Some(b) = self.blocks.get(&key.app_id) {
            return Ok(*b);
        }
        let b = block_of(self.conn, key.app_id)?;
        self.blocks.insert(key.app_id, b);
        Ok(b)
    }

    /// Whose the time is, as the timeline names it.
    pub(super) fn owner(&mut self, key: &SampleKey) -> Result<Owner> {
        let of = (key.app_id, key.site_id, key.alias_id, key.private);
        if let Some(o) = self.owners.get(&of) {
            return Ok(o.clone());
        }
        let o = owner_of(self.conn, key)?;
        self.owners.insert(of, o.clone());
        Ok(o)
    }

    /// The registrable domain of a site id, as the Browser block groups it.
    pub(super) fn domain(&mut self, site: i64) -> Result<Option<String>> {
        if let Some(d) = self.domains.get(&site) {
            return Ok(d.clone());
        }
        let d: Option<String> = self
            .conn
            .query_row("SELECT domain FROM sites WHERE id = ?1", [site], |r| {
                r.get(0)
            })
            .optional()?;
        let d = d.map(|d| tracker_base::web::psl::registrable_domain(&d).to_owned());
        self.domains.insert(site, d.clone());
        Ok(d)
    }

    pub(super) fn url(&mut self, url: i64) -> Result<Option<String>> {
        if let Some(u) = self.urls.get(&url) {
            return Ok(u.clone());
        }
        let u: Option<String> = self
            .conn
            .query_row("SELECT url FROM urls WHERE id = ?1", [url], |r| r.get(0))
            .optional()?;
        self.urls.insert(url, u.clone());
        Ok(u)
    }

    pub(super) fn title(&mut self, title: i64) -> Result<Option<String>> {
        if let Some(t) = self.titles.get(&title) {
            return Ok(t.clone());
        }
        let t: Option<String> = self
            .conn
            .query_row("SELECT text FROM titles WHERE id = ?1", [title], |r| {
                r.get(0)
            })
            .optional()?;
        self.titles.insert(title, t.clone());
        Ok(t)
    }
}
