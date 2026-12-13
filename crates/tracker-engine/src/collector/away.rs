//! Away tracking (SPEC §4.3): which away causes are in effect.
//!
//! Causes overlap: a PC can be locked and then put to sleep, or locked and
//! then switched to another user. Each cause is cleared only by its own
//! "leave" event, so resuming from sleep onto the lock screen stays away
//! until the unlock. The reported reason is the strongest cause in effect.

use tracker_base::model::{AwayReason, SystemEventKind};

/// The away causes currently in effect. Pure; no clock.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AwayFlags {
    locked: bool,
    asleep: bool,
    disconnected: bool,
    /// Log off / shut down: never cleared.
    ended: bool,
}

impl AwayFlags {
    pub fn new() -> Self {
        Self::default()
    }

    /// Applies one event.
    ///
    /// - `Lock`/`Suspend`/`Disconnect`/`EndSession` set their cause.
    /// - `Unlock` clears lock and disconnect (an unlocked session is connected).
    /// - `Resume` clears sleep; `Connect` clears disconnect.
    pub fn apply(&mut self, kind: SystemEventKind) {
        match kind {
            SystemEventKind::Lock => self.locked = true,
            SystemEventKind::Unlock => {
                self.locked = false;
                self.disconnected = false;
            }
            SystemEventKind::Suspend => self.asleep = true,
            SystemEventKind::Resume => self.asleep = false,
            SystemEventKind::Disconnect => self.disconnected = true,
            SystemEventKind::Connect => self.disconnected = false,
            SystemEventKind::EndSession => self.ended = true,
        }
    }

    /// The away reason, or `None` when the user is present. Priority:
    /// shutdown > sleep > disconnect > lock.
    pub const fn reason(&self) -> Option<AwayReason> {
        if self.ended {
            Some(AwayReason::Shutdown)
        } else if self.asleep {
            Some(AwayReason::Sleep)
        } else if self.disconnected {
            Some(AwayReason::Disconnect)
        } else if self.locked {
            Some(AwayReason::Lock)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use SystemEventKind::*;

    fn after(events: &[SystemEventKind]) -> Option<AwayReason> {
        let mut f = AwayFlags::new();
        for &e in events {
            f.apply(e);
        }
        f.reason()
    }

    #[test]
    fn present_by_default() {
        assert_eq!(after(&[]), None);
    }

    #[test]
    fn each_cause_and_its_leave_event() {
        assert_eq!(after(&[Lock]), Some(AwayReason::Lock));
        assert_eq!(after(&[Lock, Unlock]), None);
        assert_eq!(after(&[Suspend]), Some(AwayReason::Sleep));
        assert_eq!(after(&[Suspend, Resume]), None);
        assert_eq!(after(&[Disconnect]), Some(AwayReason::Disconnect));
        assert_eq!(after(&[Disconnect, Connect]), None);
        assert_eq!(after(&[EndSession]), Some(AwayReason::Shutdown));
    }

    #[test]
    fn resume_onto_the_lock_screen_stays_away() {
        assert_eq!(after(&[Lock, Suspend]), Some(AwayReason::Sleep));
        assert_eq!(after(&[Lock, Suspend, Resume]), Some(AwayReason::Lock));
        assert_eq!(after(&[Lock, Suspend, Resume, Unlock]), None);
    }

    #[test]
    fn user_switch_and_back() {
        assert_eq!(after(&[Lock, Disconnect]), Some(AwayReason::Disconnect));
        assert_eq!(after(&[Lock, Disconnect, Connect]), Some(AwayReason::Lock));
        assert_eq!(after(&[Lock, Disconnect, Unlock]), None);
    }

    #[test]
    fn leave_events_without_a_cause_are_harmless() {
        assert_eq!(after(&[Unlock, Resume, Connect]), None);
    }

    #[test]
    fn end_session_is_final() {
        assert_eq!(
            after(&[EndSession, Unlock, Resume, Connect]),
            Some(AwayReason::Shutdown)
        );
    }
}
