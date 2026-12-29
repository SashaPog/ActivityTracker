//! The open segments of the background layers (SPEC §3.3): one for each
//! source that plays. They never touch `main`. No storage, as
//! [`super::main_track`].

use tracker_base::model::{Layer, PassiveReason, SampleKey, Segment};
use tracker_store::Result;

use super::journal::Written;
use super::merger::{MERGE_GAP_MS, Merge, Merger};

/// The open segment of one source.
#[derive(Debug)]
struct Source {
    merger: Merger,
    /// `end_ms` of the open segment as last written.
    written_end_ms: i64,
}

impl Source {
    fn new() -> Self {
        Self {
            merger: Merger::new(),
            written_end_ms: i64::MIN,
        }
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

    /// Ends the open segment, at `t_ms` at the latest; returns it if it has
    /// to be written.
    fn end_at(&mut self, t_ms: i64) -> Option<Segment> {
        let mut seg = self.merger.close()?;
        seg.end_ms = seg.end_ms.min(t_ms).max(seg.start_ms);
        self.is_unwritten(&seg).then_some(seg)
    }

    /// Too long quiet at `ts_ms` to be heard on in the same segment.
    fn is_over(&self, ts_ms: i64) -> bool {
        let open = self.merger.open();
        open.is_none_or(|s| ts_ms - s.end_ms > MERGE_GAP_MS)
    }
}

/// One background layer: the sources heard lately, and the time it covers.
#[derive(Debug, Default)]
pub struct SideTrack {
    sources: Vec<Source>,
    /// `[start, end)` of the recorded time from the live snapshot's settled
    /// point on (older spans are dropped by [`SideTrack::forget_before`]).
    /// In order and apart: time that two sources share counts once.
    recent: Vec<(i64, i64)>,
}

impl SideTrack {
    /// Adds a sample; returns a segment it closed that has to be written.
    /// A source that went quiet leaves its segment open: it grows again if
    /// the sound is back within the merge gap.
    pub fn push(
        &mut self,
        ts_ms: i64,
        key: SampleKey,
        reason: PassiveReason,
    ) -> Result<Option<Segment>> {
        let found = self.sources.iter_mut().position(|s| {
            let open = s.merger.open();
            open.is_some_and(|o| o.key == key)
        });
        let at = found.unwrap_or_else(|| {
            self.sources.push(Source::new());
            self.sources.len() - 1
        });
        let Some(source) = self.sources.get_mut(at) else {
            return Ok(None);
        };
        let merged = source.merger.push(ts_ms, key)?;
        source.merger.add_reason(reason);
        if let Some(open) = source.merger.open() {
            join(&mut self.recent, (open.start_ms, open.end_ms));
        }
        Ok(match merged {
            Merge::Started { closed } => closed.map(|s| *s).filter(|s| source.is_unwritten(s)),
            Merge::Extended => None,
        })
    }

    /// Lets go of the sources that are over at `ts_ms`; returns what of them
    /// has to be written.
    pub fn retire(&mut self, ts_ms: i64) -> Vec<Segment> {
        let mut closed = Vec::new();
        self.sources.retain_mut(|source| {
            let over = source.is_over(ts_ms);
            if over {
                closed.extend(source.end_at(i64::MAX));
            }
            !over
        });
        closed
    }

    /// Ends every open segment, at `t_ms` at the latest.
    fn end_at(&mut self, t_ms: i64) -> Vec<Segment> {
        for span in &mut self.recent {
            span.1 = span.1.min(t_ms).max(span.0);
        }
        let sources = self.sources.drain(..);
        sources.filter_map(|mut s| s.end_at(t_ms)).collect()
    }

    /// The recorded time from the last [`SideTrack::forget_before`] on.
    pub fn recent(&self) -> &[(i64, i64)] {
        &self.recent
    }

    /// What plays now: the sources of the open segments, unless they went
    /// quiet before `now_ms`.
    fn playing(&self, now_ms: i64) -> impl Iterator<Item = SampleKey> {
        let open = self.sources.iter().filter_map(|s| s.merger.open());
        open.filter(move |s| s.end_ms >= now_ms).map(|s| s.key)
    }

    fn to_write(&self) -> impl Iterator<Item = &Segment> {
        self.sources.iter().filter_map(Source::to_write)
    }

    /// An open segment was stored.
    fn written(&mut self, stored: &Written) {
        let source = self.sources.iter_mut().find(|s| {
            let open = s.merger.open();
            open.is_some_and(|o| o.key == stored.key && o.start_ms == stored.start_ms)
        });
        if let Some(source) = source {
            source.merger.set_open_id(stored.id);
            source.written_end_ms = stored.end_ms;
        }
    }

    /// The time before `t_ms` is stored and settled.
    fn forget_before(&mut self, t_ms: i64) {
        self.recent.retain(|&(_, end)| end > t_ms);
    }
}

/// Adds a span to spans that are in order and apart, and keeps them so.
fn join(spans: &mut Vec<(i64, i64)>, (mut start, mut end): (i64, i64)) {
    spans.retain(|&(from, to)| {
        let apart = to < start || from > end;
        if !apart {
            (start, end) = (start.min(from), end.max(to));
        }
        apart
    });
    let at = spans.partition_point(|&(from, _)| from < start);
    spans.insert(at, (start, end));
}

/// Both background layers.
#[derive(Debug, Default)]
pub struct SideTracks {
    watch: SideTrack,
    audio: SideTrack,
}

impl SideTracks {
    pub fn watch(&self) -> &SideTrack {
        &self.watch
    }

    pub fn audio(&self) -> &SideTrack {
        &self.audio
    }

    /// What plays at `now_ms`: the watched ones first.
    pub fn playing(&self, now_ms: i64) -> Vec<SampleKey> {
        let watch = self.watch.playing(now_ms);
        watch.chain(self.audio.playing(now_ms)).collect()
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
    pub fn to_write(&self) -> impl Iterator<Item = &Segment> {
        self.watch.to_write().chain(self.audio.to_write())
    }

    /// An open segment of a background layer was stored.
    pub fn written(&mut self, stored: &Written) {
        if let Some(track) = self.track(stored.layer) {
            track.written(stored);
        }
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
            kept_id: None,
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

    #[test]
    fn two_sources_of_a_layer_are_recorded_and_their_time_counts_once() {
        let mut side = SideTracks::default();
        let first = key(Layer::BgAudio);
        let second = SampleKey {
            app_id: Some(AppId(2)),
            ..first
        };
        let track = side.track(Layer::BgAudio).expect("audio");
        for t in [T0, T0 + 1000] {
            for source in [first, second] {
                let closed = track.push(t, source, PassiveReason::AUDIO);
                assert_eq!(closed.expect("sample"), None);
            }
        }
        assert_eq!(track.recent(), [(T0, T0 + 2000)]);
        assert_eq!(side.playing(T0 + 2000), [first, second]);
        assert_eq!(side.to_write().count(), 2);

        let track = side.track(Layer::BgAudio).expect("audio");
        let later = T0 + 2000 + MERGE_GAP_MS + 1;
        track
            .push(later, first, PassiveReason::AUDIO)
            .expect("sample");
        assert_eq!(track.retire(later).len(), 1, "the quiet one is let go");
    }
}
