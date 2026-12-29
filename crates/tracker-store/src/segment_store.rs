//! The seam between the engine and the database.

use rusqlite::Connection;
use tracker_base::model::{
    AppId, CountPart, IdleRules, KeptId, RuleId, Segment, SegmentId, SiteId, TitleId, UrlId,
};
use tracker_base::privacy::KeptName;

use crate::repo::ActivityKey;
use crate::repo::PastChange;
use crate::salt::Salt;
use crate::{Result, repo};

/// What the engine needs from storage.
pub trait SegmentStore {
    /// Id of the app `exe_name`; `exe_path` is empty when unknown. A
    /// `description` (FileDescription) becomes the app's display name while
    /// it has none.
    fn app_id(
        &mut self,
        exe_name: &str,
        exe_path: &str,
        description: Option<&str>,
        now_ms: i64,
    ) -> Result<AppId>;
    /// Whether `app` is a game, by detection or by the user (SPEC §4.2).
    fn is_game(&mut self, app: AppId) -> Result<bool>;
    /// Whether the block and allow lists of `part` let the app, and the site
    /// it shows, count (SPEC §4.2).
    fn may_count(
        &mut self,
        part: CountPart,
        app: Option<AppId>,
        site: Option<SiteId>,
    ) -> Result<bool>;
    /// How idle time in `app` is judged; `None`: the desktop (SPEC §4.2).
    fn idle_rules(&mut self, app: Option<AppId>) -> Result<IdleRules>;
    /// The same for an app that may not be stored.
    fn idle_rules_of(&mut self, exe_name: &str, exe_path: &str) -> Result<IdleRules>;
    /// A Hidden rule covers the activity that is being recorded.
    fn mark_hidden(&mut self, key: ActivityKey, rule: RuleId) -> Result<()>;
    /// Id of the real names an alias rule keeps; `None` if the rule is gone.
    fn kept_id(&mut self, rule: RuleId, name: &KeptName) -> Result<Option<KeptId>>;
    /// Changes stored time as privacy asks (SPEC §6.3, §6.5).
    fn change_past(&mut self, change: &PastChange, salt: &Salt) -> Result<usize>;
    /// Id of a non-empty window title.
    fn title_id(&mut self, text: &str) -> Result<TitleId>;
    /// Ids of a site and, if given, a normalized URL on it (SPEC §5.1).
    fn url_ids(&mut self, site: &str, url: Option<&str>) -> Result<(SiteId, Option<UrlId>)>;
    /// The video at `url` has this genre (SPEC §7.6).
    fn url_genre(&mut self, url: UrlId, genre: &str) -> Result<()>;
    /// Writes `segs` in one transaction: a segment with an id has its end
    /// updated, one without is inserted. Returns their ids in order; on error
    /// nothing is written.
    fn write_segments(&mut self, segs: &[Segment]) -> Result<Vec<SegmentId>>;
    /// Atomically replaces the stored time covered by `segs` with `segs`
    /// (retroactive rewrite); returns their new ids in order.
    fn replace_segments(&mut self, segs: &[Segment]) -> Result<Vec<SegmentId>>;
    /// Moves the segments that start at `from_ms` or later `by_ms` earlier,
    /// on every layer (SPEC §2.3).
    fn move_segments_back(&mut self, from_ms: i64, by_ms: i64) -> Result<()>;
    /// The end of the last stored `main` segment, `None` without one.
    fn stored_end_ms(&mut self) -> Result<Option<i64>>;
    /// Removes the stored time from `t_ms` on, on every layer.
    fn cut_after(&mut self, t_ms: i64) -> Result<()>;
}

impl SegmentStore for Connection {
    fn app_id(
        &mut self,
        exe_name: &str,
        exe_path: &str,
        description: Option<&str>,
        now_ms: i64,
    ) -> Result<AppId> {
        let path = (!exe_path.is_empty()).then_some(exe_path);
        let id = repo::upsert_app(self, exe_name, path, now_ms)?;
        if let Some(name) = description {
            repo::set_display_name_if_missing(self, id, name)?;
        }
        Ok(id)
    }

    fn is_game(&mut self, app: AppId) -> Result<bool> {
        repo::is_game(self, app)
    }

    fn may_count(
        &mut self,
        part: CountPart,
        app: Option<AppId>,
        site: Option<SiteId>,
    ) -> Result<bool> {
        repo::may_count(self, part, app, site)
    }

    fn idle_rules(&mut self, app: Option<AppId>) -> Result<IdleRules> {
        repo::idle_rules(self, app)
    }

    fn idle_rules_of(&mut self, exe_name: &str, exe_path: &str) -> Result<IdleRules> {
        repo::idle_rules_of(self, exe_name, exe_path)
    }

    fn mark_hidden(&mut self, key: ActivityKey, rule: RuleId) -> Result<()> {
        repo::mark_hidden(self, key, rule)
    }

    fn kept_id(&mut self, rule: RuleId, name: &KeptName) -> Result<Option<KeptId>> {
        repo::kept_id(self, rule, name)
    }

    fn change_past(&mut self, change: &PastChange, salt: &Salt) -> Result<usize> {
        repo::change_past(self, change, salt)
    }

    fn title_id(&mut self, text: &str) -> Result<TitleId> {
        repo::upsert_title(self, text)
    }

    fn url_ids(&mut self, site: &str, url: Option<&str>) -> Result<(SiteId, Option<UrlId>)> {
        let site_id = repo::upsert_site(self, site)?;
        let url_id = url
            .map(|u| repo::upsert_url(self, site_id, u))
            .transpose()?;
        Ok((site_id, url_id))
    }

    fn url_genre(&mut self, url: UrlId, genre: &str) -> Result<()> {
        repo::set_url_genre(self, url, genre)
    }

    fn write_segments(&mut self, segs: &[Segment]) -> Result<Vec<SegmentId>> {
        repo::write_segments(self, segs)
    }

    fn replace_segments(&mut self, segs: &[Segment]) -> Result<Vec<SegmentId>> {
        repo::replace_segments(self, segs)
    }

    fn move_segments_back(&mut self, from_ms: i64, by_ms: i64) -> Result<()> {
        repo::move_segments_back(self, from_ms, by_ms)
    }

    fn stored_end_ms(&mut self) -> Result<Option<i64>> {
        repo::stored_end_ms(self)
    }

    fn cut_after(&mut self, t_ms: i64) -> Result<()> {
        repo::cut_after(self, t_ms)
    }
}
