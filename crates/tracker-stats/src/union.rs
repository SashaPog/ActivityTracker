//! Time that several sources share is time once: the background layers record
//! every source that plays, so their segments may overlap (SPEC §3.3).

/// Adds up how much time spans cover. Give them in the order they begin.
#[derive(Debug, Clone, Copy)]
pub struct Union {
    ms: i64,
    until_ms: i64,
}

impl Default for Union {
    fn default() -> Self {
        Self {
            ms: 0,
            until_ms: i64::MIN,
        }
    }
}

impl Union {
    pub fn add(&mut self, from_ms: i64, to_ms: i64) {
        self.ms += (to_ms - from_ms.max(self.until_ms)).max(0);
        self.until_ms = self.until_ms.max(to_ms);
    }

    /// The covered time so far.
    pub fn ms(&self) -> i64 {
        self.ms
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_time_counts_once() {
        let mut union = Union::default();
        for (from, to) in [(0, 10), (5, 8), (5, 15), (20, 30)] {
            union.add(from, to);
        }
        assert_eq!(union.ms(), 25);
    }
}
