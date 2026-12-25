//! The open segments of the background layers (SPEC §3.3). They never touch
//! `main`. No storage, as [`super::main_track`].

use tracker_base::model::{Layer, PassiveReason, SampleKey, Segment, SegmentId};
use tracker_store::Result;

use super::merger::{Merge, Merger};

/// One background layer: its open segment and the source behind it.
#[derive(Debug)]
pub struct SideTrack {
    merger: Merger,
    /// `end_ms` of the open segment as last written.
    written_end_ms: i64,
    /// `[start, end)` of the recorded time from the live snapshot's settled
    /// point on (older spans are dropped by [`SideTrack::forget_before`]).
    recent: Vec<(i64, i64)>,
}

impl SideTrack {
    fn new() -> Self {
        Self {
            merger: Merger::new(),
            written_end_ms: i64::MIN,
            recent: Vec::new(),
        }
    }

    /// Adds a sample; returns a segment it closed that has to be written.
    /// A source that went quiet leaves its segment open: it grows again if
    /// the sound is back within the merge gap.
    pub fn push(
        &mut self,
        ts_ms: i64,
        key: SampleKey,
        reason: PassiveReason,
    ) -> Result<Option<Segment>> {
        let merged = self.merger.push(ts_ms, key)?;
        self.merger.add_reason(reason);
        if let Some(open) = self.merger.open() {
            match self.recent.last_mut() {
                Some(last) if last.0 == open.start_ms => last.1 = open.end_ms,
                _ => self.recent.push((open.start_ms, open.end_ms)),
            }
        }
        Ok(match merged {
            Merge::Started { closed } => closed.filter(|s| self.is_unwritten(s)),
            Merge::Extended => None,
        })
    }

    /// Ends the open segment, at `t_ms` at the latest; returns it if it has
    /// to be written.
    fn end_at(&mut self, t_ms: i64) -> Option<Segment> {
        let mut seg = self.merger.close()?;
        seg.end_ms = seg.end_ms.min(t_ms).max(seg.start_ms);
        if let Some(last) = self.recent.last_mut() {
            last.1 = seg.end_ms;
        }
        self.is_unwritten(&seg).then_some(seg)
    }

    /// The recorded time from the last [`SideTrack::forget_before`] on.
    pub fn recent(&self) -> &[(i64, i64)] {
        &self.recent
    }

    /// What plays now: the source of the open segment, unless it went quiet
    /// before `now_ms`.
    fn playing(&self, now_ms: i64) -> Option<SampleKey> {
        let open = self.merger.open()?;
        (open.end_ms >= now_ms).then_some(open.key)
    }

    /// The time before `t_ms` is stored and settled.
    fn forget_before(&mut self, t_ms: i64) {
        self.recent.retain(|&(_, end)| end > t_ms);
    }

    fn is_unwritten(&self, seg: &Segment) -> bool {
        match seg.id {
            Some(_) => seg.end_ms != self.written_end_ms,
            None => seg.end_ms > seg.start_ms,
        }
    }

    /// The open segment, if it has to be written.
    fn to_write(&self) -> Option<&Segment> {
        self.merger.open().filter(|s| self.is_unwritten(s))
    }

    /// The open segment was stored as `id` up to `end_ms`.
    pub fn written(&mut self, id: SegmentId, end_ms: i64) {
        self.merger.set_open_id(id);
        self.written_end_ms = end_ms;
    }
}

/// Both background layers.
#[derive(Debug)]
pub struct SideTracks {
    watch: SideTrack,
    audio: SideTrack,
}

impl Default for SideTracks {
    fn default() -> Self {
        Self {
            watch: SideTrack::new(),
            audio: SideTrack::new(),
        }
    }
}

impl SideTracks {
    pub fn watch(&self) -> &SideTrack {
        &self.watch
    }

    pub fn audio(&self) -> &SideTrack {
        &self.audio
    }

    /// What each layer plays at `now_ms`: the watched one first.
    pub fn playing(&self, now_ms: i64) -> Vec<SampleKey> {
        let tracks = [&self.watch, &self.audio];
        tracks.iter().filter_map(|t| t.playing(now_ms)).collect()
    }

    /// The track of a background layer; `None` for `main`.
    pub fn track(&mut self, layer: Layer) -> Option<&mut SideTrack> {
        match layer {
            Layer::BgWatch => Some(&mut self.watch),
            Layer::BgAudio => Some(&mut self.audio),
            Layer::Main => None,
        }
    }

    /// Ends the open segments, at `t_ms` at the latest: the user went away,
    /// tracking paused or the clock jumped. Returns those to write.
    pub fn end_at(&mut self, t_ms: i64) -> impl Iterator<Item = Segment> {
        let (watch, audio) = (self.watch.end_at(t_ms), self.audio.end_at(t_ms));
        watch.into_iter().chain(audio)
    }

    /// The open segments that have to be written.
    /// Closes the open segment of one layer at `t_ms`.
    pub fn end(&mut self, layer: Layer, t_ms: i64) -> Option<Segment> {
        self.track(layer)?.end_at(t_ms)
    }

    pub fn to_write(&self) -> impl Iterator<Item = &Segment> {
        self.watch
            .to_write()
            .into_iter()
            .chain(self.audio.to_write())
    }

    /// The time before `t_ms` is stored and settled.
    pub fn forget_before(&mut self, t_ms: i64) {
        self.watch.forget_before(t_ms);
        self.audio.forget_before(t_ms);
    }
}

#[cfg(test)]
mod tests {
    use tracker_base::model::{AppId, State};

    use super::*;

    const T0: i64 = 1_000_000;

    fn key(layer: Layer) -> SampleKey {
        SampleKey {
            layer,
            state: State::Passive,
            app_id: Some(AppId(1)),
            title_id: None,
            url_id: None,
            site_id: None,
            alias_id: None,
            addr_hash: None,
            private: false,
            away_reason: None,
        }
    }

    #[test]
    fn a_layer_plays_until_its_source_goes_quiet() {
        let mut side = SideTracks::default();
        let audio = key(Layer::BgAudio);
        let track = side.track(Layer::BgAudio).expect("audio");
        track.push(T0, audio, PassiveReason::AUDIO).expect("sample");
        let end = track.recent().last().expect("span").1;
        assert_eq!(side.playing(end), [audio]);
        assert_eq!(side.playing(end + 1000), []);
    }
}
