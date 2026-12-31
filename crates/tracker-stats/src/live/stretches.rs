//! Whose the live time is, piece by piece: the newest end of the timeline,
//! before it is stored.

use tracker_base::live::LivePiece;
use tracker_store::Result;

use super::names::Names;
use super::{LiveBar, LiveDay};
use crate::timeline::Owner;

/// Live time in one state of one owner. Without titles and addresses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveStretch {
    pub bar: LiveBar,
    pub owner: Owner,
}

/// Adds `p`, which is `bar` inside the day, or lengthens the last stretch.
pub(super) fn add(
    day: &mut LiveDay,
    names: &mut Names<'_>,
    p: &LivePiece,
    bar: LiveBar,
) -> Result<()> {
    let owner = names.owner(&p.key)?;
    match day.stretches.last_mut() {
        Some(last) if last.owner == owner && last.bar.goes_on_in(&bar) => {
            last.bar.end_ms = bar.end_ms;
        }
        _ => day.stretches.push(LiveStretch { bar, owner }),
    }
    Ok(())
}
