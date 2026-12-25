//! The unlock session of the PIN (SPEC §6.5), held in memory only. Times are
//! of a monotonic clock, in ms.

/// A session ends after this long without use of the UI.
pub const IDLE_MS: u64 = 5 * 60_000;

/// Locked until [`Unlock::open`].
#[derive(Debug, Clone, Copy, Default)]
pub struct Unlock {
    last_use_ms: Option<u64>,
}

impl Unlock {
    /// The right PIN was given.
    pub fn open(&mut self, now_ms: u64) {
        self.last_use_ms = Some(now_ms);
    }

    /// The UI was used; an ended session stays ended.
    pub fn touch(&mut self, now_ms: u64) {
        if self.is_open(now_ms) {
            self.last_use_ms = Some(now_ms);
        }
    }

    pub fn lock(&mut self) {
        self.last_use_ms = None;
    }

    pub fn is_open(&self, now_ms: u64) -> bool {
        self.last_use_ms
            .is_some_and(|used| now_ms.saturating_sub(used) < IDLE_MS)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_session_ends_after_five_minutes_without_use_or_when_locked() {
        let mut u = Unlock::default();
        assert!(!u.is_open(0));
        u.open(1000);
        assert!(u.is_open(1000 + IDLE_MS - 1));
        u.touch(2000);
        assert!(u.is_open(2000 + IDLE_MS - 1));
        assert!(!u.is_open(2000 + IDLE_MS));
        u.touch(2000 + IDLE_MS);
        assert!(!u.is_open(2000 + IDLE_MS), "use does not reopen it");
        u.open(0);
        u.lock();
        assert!(!u.is_open(0));
    }
}
