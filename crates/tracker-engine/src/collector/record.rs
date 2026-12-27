//! What one sample adds to the tracks: the window in front, and what plays
//! beside it.

use tracker_base::draft::Beside;
use tracker_base::model::{CountPart, Layer, PassiveReason, SampleKey, State};
use tracker_store::{Result, SegmentStore};

use super::Collector;
use super::dictionary::Ids;
use super::gate::{self, Cleared};
use super::idle_judge::Front;

/// The sample of the window in front.
pub(super) fn record<S: SegmentStore>(
    c: &mut Collector<S>,
    ts_ms: i64,
    key: SampleKey,
    signal: PassiveReason,
) -> Result<()> {
    if key.state == State::Active {
        c.judge.add_pending(ts_ms, key, signal);
    }
    c.merge(ts_ms, key)?;
    if key.state == State::Passive {
        c.main.add_reason(signal);
    }
    Ok(())
}

/// The window in front is not recorded at all (SPEC §6.3).
pub(super) fn leave_out<S: SegmentStore>(c: &mut Collector<S>) {
    c.judge.leave_out();
    c.journal.queue(c.main.close());
    c.live.on_pause();
}

/// Adds what plays beside the window in front to a layer (SPEC §3.3): every
/// source that may be recorded.
pub(super) fn beside<S: SegmentStore>(
    c: &mut Collector<S>,
    layer: Layer,
    sources: Vec<Beside<'_>>,
    ts_ms: i64,
) -> Result<()> {
    for source in sources {
        one_beside(c, layer, source, ts_ms)?;
    }
    if let Some(track) = c.side.track(layer) {
        c.journal.queue(track.retire(ts_ms));
    }
    Ok(())
}

fn one_beside<S: SegmentStore>(
    c: &mut Collector<S>,
    layer: Layer,
    source: Beside<'_>,
    ts_ms: i64,
) -> Result<()> {
    let Beside { names, reason } = source;
    let cleared = gate::clear(names, &c.policy);
    if !cleared.is_recorded() {
        return Ok(());
    }
    let store = &mut c.journal.store;
    let ids = c.dictionary.ids(store, layer, Some(&cleared), ts_ms)?;
    if !store.may_count(CountPart::Background, ids.app, ids.site)? {
        return Ok(());
    }
    // A game is played, not watched or listened to beside something else.
    if let Some(app) = ids.app
        && store.is_game(app)?
    {
        return Ok(());
    }
    if let Some(track) = c.side.track(layer) {
        let closed = track.push(ts_ms, ids.key(layer, State::Passive), reason)?;
        c.journal.queue(closed);
    }
    Ok(())
}

/// The signals of a sample that the passive lists let count for what is in
/// front.
pub(super) fn counted_signals(
    store: &mut impl SegmentStore,
    ids: Ids,
    signals: PassiveReason,
) -> Result<PassiveReason> {
    if signals.is_empty() || store.may_count(CountPart::Passive, ids.app, ids.site)? {
        return Ok(signals);
    }
    Ok(PassiveReason::NONE)
}

/// Whose idle rules count for `front`, stored under `ids`.
pub(super) fn judged_front<'a>(front: Option<&'a Cleared<'_>>, ids: Ids) -> Front<'a> {
    match (ids.app, front) {
        (Some(app), _) => Front::App(app),
        (None, Some(cleared)) => Front::Unstored {
            exe_name: &cleared.names().exe_name,
            exe_path: &cleared.names().exe_path,
        },
        (None, None) => Front::Desktop,
    }
}
